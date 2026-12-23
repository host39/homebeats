import type { TrackResponse } from "@homebeats/contracts";
import { useQuery } from "@tanstack/react-query";
import { fetchLyrics, fetchTrack, saveLyrics, suggestLyrics } from "@web/api/library";
import Button from "@web/components/Button/Button";
import { Confirm } from "@web/components/Dialog/Confirm";
import { Choice } from "@web/components/Form/Choice";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { ListHeader } from "@web/components/Library/ListHeader";
import { notify } from "@web/components/Shell/Notices";
import { Loaded } from "@web/components/Suspense/Loaded";
import { useSuggestions } from "@web/components/Tracks/Suggestions";
import { plural } from "@web/format";
import { useMutate } from "@web/hooks/useMutate";
import {
  formatLrc,
  type Line,
  type Lrc,
  nextUntimed,
  parseLrc,
  rewrite,
  stamp,
} from "@web/library/lrc";
import { playTracks, seek, usePlayer } from "@web/player/player";
import { current } from "@web/player/queue";
import path from "@web/routes/path";
import { type FC, useCallback, useEffect, useRef, useState } from "react";
import { LuClock, LuPlay } from "react-icons/lu";
import { useNavigate, useParams } from "react-router-dom";

const MODES = { plain: "Plain Text", sync: "Sync Lines", raw: "Raw LRC" };
type Mode = keyof typeof MODES;

const LyricsPage: FC = () => {
  const { id = "" } = useParams();
  const track = useQuery({ queryKey: ["library", "track", id], queryFn: () => fetchTrack(id) });
  const lyrics = useQuery({
    queryKey: ["lyrics", id],
    queryFn: () => fetchLyrics(id),
    // The editor starts from the first answer.
    staleTime: 0,
    refetchOnWindowFocus: false,
  });
  return (
    <Loaded of={track}>
      <Loaded of={lyrics}>
        {track.data && lyrics.data !== undefined && (
          <LyricsEditor key={id} track={track.data} saved={lyrics.data?.text ?? ""} />
        )}
      </Loaded>
    </Loaded>
  );
};

const isUntimed = (line: Line) => line.startMs === null && line.text.trim() !== "";

/** The words of a song, and the time of each line. */
const LyricsEditor: FC<{ track: TrackResponse; saved: string }> = ({ track, saved }) => {
  const navigate = useNavigate();
  const [lrc, setLrc] = useState(() => parseLrc(saved));
  /** What is typed as LRC. It is read when the person leaves that view. */
  const [raw, setRaw] = useState<string | null>(null);
  const [mode, setMode] = useState<Mode>(lrc.lines.length > 0 ? "sync" : "plain");
  const [asking, setAsking] = useState(false);

  const draft = raw === null ? lrc : parseLrc(raw);
  const text = raw ?? formatLrc(lrc);
  const untimed = draft.lines.filter(isUntimed).length;
  const isPartlyTimed = untimed > 0 && draft.lines.some((line) => line.startMs !== null);

  const load = (next: Lrc) => {
    setLrc(next);
    setRaw(mode === "raw" ? formatLrc(next) : null);
  };
  const show = (next: Mode) => {
    setLrc(draft);
    setRaw(next === "raw" ? text : null);
    setMode(next);
  };
  const leave = () => navigate(path.album(track.albumId));
  const save = useMutate(() => saveLyrics(track.id, text), ["lyrics"]);
  const finish = async () => {
    await save.mutateAsync(undefined);
    notify("Lyrics saved");
    leave();
  };

  const suggestions = useSuggestions({
    action: "Find Lyrics Online",
    load: () => suggestLyrics(track.id),
    describe: (found) => ({
      title: `${found.title}, ${found.artist}`,
      detail: found.lyrics.synced ? "With Times" : "Without Times",
    }),
    onPick: (found) => load(parseLrc(found.lyrics.text)),
  });

  return (
    <>
      <PageTitle page={`Lyrics, ${track.title}`} />
      <ListHeader title={`Lyrics, ${track.title}`} back={path.album(track.albumId)}>
        {suggestions.button}
        <button type="button" className="quiet-button max-lg:hidden" onClick={leave}>
          Cancel
        </button>
        <Button
          variant="primary"
          disabled={save.isPending || !track.changeable}
          onClick={() => (isPartlyTimed ? setAsking(true) : void finish().catch(() => undefined))}
        >
          Save to File
        </Button>
      </ListHeader>
      <p className="-mt-2 mb-3 text-muted lg:pl-11">
        Play the Song and Press Space at the Start of Each Line. Saved as LRC Next to the Song.
      </p>
      <div className="mb-3">
        <Choice label="How to edit" options={MODES} value={mode} onChange={show} />
      </div>
      {suggestions.list}
      {mode === "sync" && (
        <SyncLines
          track={track}
          lines={lrc.lines}
          onChange={(lines) => setLrc({ ...lrc, lines })}
        />
      )}
      {mode === "plain" && (
        <textarea
          aria-label="Lyrics"
          className="field min-h-[60dvh] leading-relaxed"
          placeholder="One line of the song per line"
          value={lrc.lines.map((line) => line.text).join("\n")}
          onChange={(event) => {
            const { value } = event.currentTarget;
            setLrc({ ...lrc, lines: value === "" ? [] : rewrite(lrc.lines, value) });
          }}
        />
      )}
      {mode === "raw" && (
        <textarea
          aria-label="Lyrics as LRC"
          className="field min-h-[60dvh] font-mono leading-relaxed"
          placeholder="[00:12.00]A line with its time"
          value={text}
          onChange={(event) => setRaw(event.currentTarget.value)}
        />
      )}
      {asking && (
        <Confirm
          title="Some Lines Have No Time"
          action="Save Anyway"
          onClose={() => setAsking(false)}
          onConfirm={finish}
        >
          {plural(untimed, "line")} without a time will not show while the song plays. The words
          stay in the file.
        </Confirm>
      )}
    </>
  );
};

type SyncLinesProps = {
  track: TrackResponse;
  lines: Line[];
  onChange: (lines: Line[]) => void;
};

/** The space bar and backspace belong to the editor, except where someone types. */
function isEditorKey({ key, target }: KeyboardEvent): boolean {
  if (key !== " " && key !== "Backspace") return false;
  if (document.querySelector("dialog[open]")) return false;
  return !(target instanceof HTMLElement && target.closest("input, textarea, select"));
}

/** The song plays, and each press of the space bar gives the next line its time. */
const SyncLines: FC<SyncLinesProps> = ({ track, lines, onChange }) => {
  const isPlaying = usePlayer((state) => current(state.queue)?.track.id === track.id);
  const position = useRef(0);
  position.current = usePlayer((state) => state.position);
  const [undo, setUndo] = useState<Line[][]>([]);
  const next = nextUntimed(lines);
  const words = lines.filter((line) => line.text.trim() !== "");
  const timed = words.filter((line) => line.startMs !== null).length;

  const setTime = useCallback(
    (index: number) => {
      const line = lines[index];
      if (!line || !isPlaying) return;
      setUndo((earlier) => [...earlier, lines]);
      const startMs = Math.round(position.current * 1000);
      onChange(lines.with(index, { ...line, startMs }));
    },
    [lines, isPlaying, onChange]
  );
  const undoLast = useCallback(() => {
    const last = undo.at(-1);
    if (!last) return;
    setUndo(undo.slice(0, -1));
    onChange(last);
  }, [undo, onChange]);

  useEffect(() => {
    const press = (event: KeyboardEvent) => {
      if (!isEditorKey(event)) return;
      // Before the space bar pauses the music or presses a button.
      event.preventDefault();
      event.stopPropagation();
      if (event.key === "Backspace") undoLast();
      else if (!event.repeat) setTime(next);
    };
    // Firefox presses a button with focus when the key goes up.
    const release = (event: KeyboardEvent) => {
      if (event.key === " " && event.target instanceof HTMLButtonElement) event.preventDefault();
    };
    window.addEventListener("keydown", press, { capture: true });
    window.addEventListener("keyup", release, { capture: true });
    return () => {
      window.removeEventListener("keydown", press, { capture: true });
      window.removeEventListener("keyup", release, { capture: true });
    };
  }, [next, setTime, undoLast]);

  if (lines.length === 0) {
    return <p className="py-10 text-center text-muted">Write or find the words first.</p>;
  }
  return (
    <>
      <div className="flex min-h-9 items-center gap-3 border-b border-line px-2 text-xs font-semibold text-muted">
        <span className="w-24">Time</span>
        <span>Line</span>
      </div>
      <ol>
        {lines.map((line, index) => (
          <li
            // Lines keep their places here.
            // biome-ignore lint/suspicious/noArrayIndexKey: lines have no ids
            key={index}
            aria-current={index === next ? "step" : undefined}
            className="flex min-h-10 items-center gap-3 border-b border-line px-2 py-0.5 aria-[current]:bg-selected aria-[current]:font-semibold aria-[current]:text-accent-text"
          >
            {line.startMs === null ? (
              <span className="w-24 text-muted">{line.text.trim() ? "Not Set" : ""}</span>
            ) : (
              <button
                type="button"
                className="w-24 text-left tabular-nums hover:underline"
                aria-label={`Go to ${stamp(line.startMs)}`}
                disabled={!isPlaying}
                onClick={() => seek((line.startMs ?? 0) / 1000)}
              >
                {stamp(line.startMs)}
              </button>
            )}
            <span className="min-w-0 flex-1">{line.text}</span>
            <button
              type="button"
              className="icon-button text-base"
              aria-label={`Set the Time of Line ${index + 1} to Now`}
              title="Set to Now"
              disabled={!isPlaying}
              onClick={() => setTime(index)}
            >
              <LuClock />
            </button>
          </li>
        ))}
      </ol>
      <div className="sticky bottom-0 flex flex-wrap items-center gap-3 bg-surface py-3">
        {isPlaying ? (
          <Button
            variant="primary"
            className="min-h-11"
            disabled={next < 0}
            onClick={() => setTime(next)}
          >
            Stamp Line
            <kbd className="key-cap">Space</kbd>
          </Button>
        ) : (
          <Button variant="primary" className="min-h-11" onClick={() => playTracks([track])}>
            <LuPlay aria-hidden />
            Play the Song to Set Times
          </Button>
        )}
        <Button disabled={undo.length === 0} onClick={undoLast}>
          Undo Last
          <kbd className="key-cap">Backspace</kbd>
        </Button>
        <p role="status" className="text-muted">
          {timed} of {words.length} Lines Timed
        </p>
      </div>
    </>
  );
};

export default LyricsPage;
