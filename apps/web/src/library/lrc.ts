// Lyrics as lines with times, and as the LRC text the server keeps.

export type Line = { startMs: number | null; text: string };

export type Lrc = {
  /** Lines such as `[ar:Someone]`, kept as they are. */
  tags: string[];
  lines: Line[];
};

const TIME = /^\[(\d{1,3}):(\d{1,2}(?:[.:]\d{1,3})?)\]/;
const TAG = /^\s*\[(al|ar|au|by|length|offset|re|ti|ve):([^\]]*)\]\s*$/i;

/** `01:02.50`. */
export function stamp(milliseconds: number): string {
  const hundredths = Math.round(milliseconds / 10);
  const minutes = Math.floor(hundredths / 6000);
  const seconds = ((hundredths % 6000) / 100).toFixed(2);
  return `${String(minutes).padStart(2, "0")}:${seconds.padStart(5, "0")}`;
}

/** Takes the times off the front of a line. */
function splitTimes(raw: string): { times: number[]; rest: string } {
  const times: number[] = [];
  let rest = raw.trimStart();
  for (let found = TIME.exec(rest); found; found = TIME.exec(rest)) {
    const [whole, minutes, seconds = "0"] = found;
    times.push(Math.round((Number(minutes) * 60 + Number(seconds.replace(":", "."))) * 1000));
    rest = rest.slice(whole.length).trimStart();
  }
  return { times, rest };
}

/** A positive offset shows the lyrics earlier. It moves into the times. */
function shift(line: Line, offset: number): Line {
  return line.startMs === null ? line : { ...line, startMs: Math.max(line.startMs - offset, 0) };
}

/** Only a full set can be sorted: lines without a time stay where they are written. */
function inOrder(lines: Line[]): Line[] {
  if (lines.some((line) => line.startMs === null)) return lines;
  return lines.toSorted((left, right) => (left.startMs ?? 0) - (right.startMs ?? 0));
}

export function parseLrc(text: string): Lrc {
  const tags: string[] = [];
  const written: Line[] = [];
  let offset = 0;
  for (const raw of text.replace(/\r\n?/g, "\n").replace(/\n+$/, "").split("\n")) {
    const { times, rest } = splitTimes(raw);
    const [tag, name, value] = TAG.exec(raw) ?? [];
    // A repeated line may carry all its times at once.
    if (times.length > 0)
      for (const startMs of times) written.push({ startMs, text: rest.trimEnd() });
    else if (name?.toLowerCase() === "offset") offset = Number(value) || 0;
    else if (tag) tags.push(tag.trim());
    else written.push({ startMs: null, text: raw.trimEnd() });
  }
  const lines = written.map((line) => shift(line, offset));
  return { tags, lines: lines.length === 1 && lines[0]?.text === "" ? [] : inOrder(lines) };
}

export function formatLrc({ tags, lines }: Lrc): string {
  const written = lines.map(({ startMs, text }) =>
    startMs === null ? text : `[${stamp(startMs)}]${text}`
  );
  return [...tags, ...written].join("\n");
}

/** New words for the lines. The longest run of unchanged lines keeps its times. */
export function rewrite(lines: Line[], text: string): Line[] {
  const words = text.split("\n");
  // `kept[a][b]`: how many lines stay between `lines` from `a` and `words` from `b`.
  const kept = Array.from({ length: lines.length + 1 }, () => words.map(() => 0).concat(0));
  const stay = (a: number, b: number) => kept[a]?.[b] ?? 0;
  for (let a = lines.length - 1; a >= 0; a--) {
    for (let b = words.length - 1; b >= 0; b--) {
      const same = lines[a]?.text === words[b];
      const count = same ? 1 + stay(a + 1, b + 1) : Math.max(stay(a + 1, b), stay(a, b + 1));
      kept[a]?.splice(b, 1, count);
    }
  }
  let a = 0;
  return words.map((line, b) => {
    while (a < lines.length && lines[a]?.text !== line && stay(a + 1, b) === stay(a, b)) a++;
    const old = lines[a];
    if (old?.text !== line) return { startMs: null, text: line };
    a++;
    return old;
  });
}

/** The line to time next, or `-1` when all have a time. */
export function nextUntimed(lines: Line[]): number {
  return lines.findIndex((line) => line.startMs === null && line.text.trim() !== "");
}
