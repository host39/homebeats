import type { TagSuggestionResponse, TrackResponse } from "@homebeats/contracts";
import { useMutation, useQuery } from "@tanstack/react-query";
import { describe } from "@web/api/client";
import {
  changeArtwork,
  editTracks,
  fetchLyrics,
  fetchReleaseArtwork,
  suggestTags,
} from "@web/api/library";
import Button from "@web/components/Button/Button";
import { Dialog } from "@web/components/Dialog/Dialog";
import { Field } from "@web/components/Form/Field";
import { Problem } from "@web/components/Form/Problem";
import { notify } from "@web/components/Shell/Notices";
import { ArtworkPicker, useArtworkChange } from "@web/components/Tracks/ArtworkPicker";
import { plural } from "@web/format";
import { useMutate } from "@web/hooks/useMutate";
import { TAG_FIELDS, type TagName, type TagValues, tagChanges, tagValues } from "@web/library/tags";
import path from "@web/routes/path";
import { type FC, useState } from "react";
import { LuAlignLeft, LuChevronRight, LuImageDown, LuSearch } from "react-icons/lu";
import { Link } from "react-router-dom";

type EditTrackProps = { track: TrackResponse; onClose: () => void };

/** A phone shows these only when somebody asks for all tags. */
const RARE: TagName[] = ["albumArtist", "genre", "discNumber"];
const NARROW: TagName[] = ["trackNumber", "year"];

/** The tags and the cover of one song. */
export const EditTrack: FC<EditTrackProps> = ({ track, onClose }) => {
  const [before] = useState(() => tagValues(track));
  const [values, setValues] = useState(before);
  const [all, setAll] = useState(false);
  const artwork = useArtworkChange((image) => changeArtwork("tracks", track.id, image));
  const matches = useMutation({ mutationFn: () => suggestTags(track.id), meta: { quiet: true } });
  const fetchArt = useMutate(async () => {
    const [match] = matches.data ?? (await suggestTags(track.id));
    if (!match) throw new Error("No art was found.");
    await artwork.mutateAsync(await fetchReleaseArtwork(match.releaseId));
  }, []);

  const save = useMutate(async () => {
    const changes = tagChanges(before, values);
    if (Object.keys(changes).length === 0) return;
    const [failed] = (await editTracks([track.id], changes)).failed;
    if (failed) throw new Error(failed.message);
  }, ["library", "playlists"]);

  return (
    <Dialog
      title="Edit Tags"
      onClose={onClose}
      width="large"
      phone="full"
      footer="Written Into the File on the Server"
      onSubmit={() =>
        save.mutate(undefined, {
          onSuccess: () => {
            notify("Saved");
            onClose();
          },
        })
      }
      action={
        <Button type="submit" variant="primary" disabled={save.isPending}>
          Save
        </Button>
      }
    >
      <div className="flex flex-col gap-4 sm:flex-row sm:gap-5">
        <ArtworkPicker of="tracks" id={track.id} change={artwork}>
          <Button
            className="max-sm:hidden"
            disabled={fetchArt.isPending || artwork.isPending}
            onClick={() => fetchArt.mutate(undefined)}
          >
            <LuImageDown aria-hidden />
            Fetch Art
          </Button>
          <Button disabled={matches.isPending} onClick={() => matches.mutate()}>
            <LuSearch aria-hidden />
            Look Up Online
          </Button>
        </ArtworkPicker>
        <div className="grid flex-1 grid-cols-2 content-start gap-3">
          {TAG_FIELDS.map(({ name, label, numeric }) => (
            <div
              key={name}
              className={`${NARROW.includes(name) ? "" : "max-sm:col-span-2"} ${RARE.includes(name) && !all ? "max-sm:hidden" : ""}`}
            >
              <Field
                label={label}
                type={numeric ? "number" : "text"}
                min={numeric ? 1 : undefined}
                value={values[name]}
                onChange={(event) => setValues({ ...values, [name]: event.currentTarget.value })}
              />
            </div>
          ))}
        </div>
      </div>
      <Problem text={matches.error && describe(matches.error)} />
      {matches.data && (
        <Matches
          found={matches.data}
          values={values}
          onUse={(next) => {
            setValues(next);
            matches.reset();
          }}
        />
      )}
      <LyricsRow trackId={track.id} onLeave={onClose} />
      {!all && (
        <button type="button" className="mt-3 text-link sm:hidden" onClick={() => setAll(true)}>
          Show All Tags
        </button>
      )}
    </Dialog>
  );
};

/** Two words, or three with a comma: "Year and Genre". */
const words = new Intl.ListFormat("en", { type: "conjunction" });

type MatchesProps = {
  found: TagSuggestionResponse[];
  values: TagValues;
  onUse: (values: TagValues) => void;
};

/** What MusicBrainz knows, the best match first. Using one saves nothing yet. */
const Matches: FC<MatchesProps> = ({ found, values, onUse }) => {
  const [shown, setShown] = useState(1);
  if (found.length === 0) return <p className="mt-4 text-muted">Nothing was found.</p>;
  return (
    <ul className="mt-4 flex flex-col gap-2">
      {found.slice(0, shown).map((match, index) => {
        // Keeps what the match does not know.
        const known = Object.entries(tagValues(match)).filter(([, value]) => value !== "");
        const next = { ...values, ...Object.fromEntries(known) };
        const changed = TAG_FIELDS.filter(({ name }) => next[name] !== values[name]);
        const text = [match.title, match.album, match.artist, match.year].filter(Boolean);
        return (
          // The list never changes order.
          // biome-ignore lint/suspicious/noArrayIndexKey: suggestions have no ids
          <li key={index} className="flex items-center gap-3 rounded-lg border border-line p-3.5">
            <div className="min-w-0 flex-1">
              <p className="font-semibold">MusicBrainz Match</p>
              <p className="mt-1 text-xs text-muted">
                {text.join(", ")}.{" "}
                {changed.length === 0
                  ? "Changes Nothing."
                  : `Changes ${words.format(changed.map(({ label }) => label))} Only.`}
              </p>
            </div>
            <Button disabled={changed.length === 0} onClick={() => onUse(next)}>
              Use These Values
            </Button>
          </li>
        );
      })}
      {found.length > shown && (
        <li>
          <button type="button" className="text-link" onClick={() => setShown(found.length)}>
            {plural(found.length - shown, "Other Match", "Other Matches")}
          </button>
        </li>
      )}
    </ul>
  );
};

const LyricsRow: FC<{ trackId: string; onLeave: () => void }> = ({ trackId, onLeave }) => {
  const lyrics = useQuery({ queryKey: ["lyrics", trackId], queryFn: () => fetchLyrics(trackId) });
  const about = lyrics.data
    ? `${lyrics.data.synced ? "Synced LRC" : "Plain Text"}, ${plural(lyrics.data.lines.length, "Line")}`
    : "None";
  return (
    <Link
      to={path.lyrics(trackId)}
      onClick={onLeave}
      className="mt-4 flex items-center justify-between gap-4 max-sm:border-b max-sm:border-line max-sm:pb-3"
    >
      <span>
        Lyrics
        <span className="block text-xs text-muted">{lyrics.isPending ? "…" : about}</span>
      </span>
      <LuChevronRight className="text-xl sm:hidden" aria-hidden />
      <span className="inline-flex min-h-9 items-center gap-2 rounded-md border border-line px-3.5 text-[13px] font-semibold hover:bg-hover max-sm:hidden">
        <LuAlignLeft aria-hidden />
        Edit Lyrics
      </span>
    </Link>
  );
};
