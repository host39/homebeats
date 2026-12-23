// How plays are written before they are encrypted: many to a chapter, and every chapter of the
// same size, so that the server cannot tell how much music somebody plays.

import { playSchema } from "@web/history/plays";
import type { Play } from "@web/player/listening";
import { z } from "zod";

/** The size of a chapter before it is encrypted. It holds about 300 plays. */
const CHAPTER_BYTES = 64 * 1024;
/** Longer names are cut, so that a chapter always has room for a few plays. */
const MAX_NAME = 200;

const chapterSchema = z.object({
  /** Counts the changes. The server cannot read it, so an older copy is found out. */
  edit: z.int().positive(),
  plays: z.array(playSchema),
  padding: z.string(),
});
type Content = z.infer<typeof chapterSchema>;

const encoder = new TextEncoder();
const bytes = (value: unknown) => encoder.encode(JSON.stringify(value)).length;
const EMPTY = bytes({ edit: Number.MAX_SAFE_INTEGER, plays: [], padding: "" });

function trim(play: Play): Play {
  // By characters: half of one could not be encrypted.
  const cut = (name: string) => [...name].slice(0, MAX_NAME).join("");
  return { ...play, title: cut(play.title), artist: cut(play.artist) };
}

/** Moves as many of `added` as fit behind `plays`. Answers what is now in it and what is left. */
function fill(plays: Play[], added: Play[]): { plays: Play[]; left: Play[] } {
  const filled = [...plays];
  let size = EMPTY + plays.reduce((sum, play) => sum + bytes(play) + 1, 0);
  for (const [index, play] of added.map(trim).entries()) {
    size += bytes(play) + 1;
    if (size > CHAPTER_BYTES) return { plays: filled, left: added.slice(index) };
    filled.push(play);
  }
  return { plays: filled, left: [] };
}

/** Without a `kid`, the chapter on the server has to be replaced. */
type Sealed = { id: string; kid: string | null; plays: Play[] };

/** Plays with their longer version from `waiting`, which then no longer has them. */
function update(plays: Play[], waiting: Map<string, Play>): Play[] {
  return plays.map((play) => {
    const again = waiting.get(play.id);
    waiting.delete(play.id);
    return again && again.listenedMs > play.listenedMs ? again : play;
  });
}

/**
 * The chapters to write, by id: those that take the `added` plays, and those that still have
 * another key than `kid` or have to be replaced. A play that is there already, because the answer to an earlier sync got
 * lost, is not added again.
 */
export function distribute(
  chapters: Sealed[],
  added: Play[],
  kid: string | null,
  newId: () => string
): Map<string, Play[]> {
  const changed = new Map<string, Play[]>();
  const waiting = new Map(added.map((play) => [play.id, play]));
  const tooMany: Play[] = [];
  for (const { id, kid: sealedWith, plays } of chapters) {
    const next = update(plays, waiting);
    const grew = next.some((play, index) => play !== plays[index]);
    if (sealedWith === null) {
      // Two versions of it came together, which may be too much for one.
      const { plays: filled, left } = fill([], next);
      changed.set(id, filled);
      tooMany.push(...left);
    } else if (grew || sealedWith !== kid) changed.set(id, next);
  }
  let rest = [...waiting.values(), ...tooMany];
  for (const { id, plays } of chapters) {
    const { plays: filled, left } = fill(changed.get(id) ?? plays, rest);
    if (left.length < rest.length) changed.set(id, filled);
    rest = left;
  }
  while (rest.length > 0) {
    const { plays: filled, left } = fill([], rest);
    changed.set(newId(), filled);
    rest = left;
  }
  return changed;
}

export function pad(edit: number, plays: Play[]): Content {
  const room = CHAPTER_BYTES - bytes({ edit, plays, padding: "" });
  return { edit, plays, padding: " ".repeat(Math.max(room, 0)) };
}

export function read(content: unknown): Pick<Content, "edit" | "plays"> {
  return chapterSchema.parse(content);
}
