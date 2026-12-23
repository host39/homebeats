import { useQuery } from "@tanstack/react-query";
import { fetchLyrics, fetchTrack } from "@web/api/library";
import { Loaded } from "@web/components/Suspense/Loaded";
import { useWakeLock } from "@web/hooks/useWakeLock";
import { seek, usePlayer } from "@web/player/player";
import { setPreferences, usePreferences } from "@web/preferences";
import path from "@web/routes/path";
import { type FC, useEffect, useRef } from "react";
import { LuChevronDown, LuCircleCheck, LuPencil, LuX } from "react-icons/lu";
import { MdTextFields } from "react-icons/md";
import { Link } from "react-router-dom";

type Line = { startMs: number | null; text: string };

/** The last line that has started, or `-1` before the first. */
function currentLine(lines: Line[], positionMs: number): number {
  return lines.findLastIndex((line) => line.startMs !== null && line.startMs <= positionMs);
}

/** The words of the current song. With times, they follow the music and take a click. */
export const LyricsView: FC<{ trackId: string }> = ({ trackId }) => {
  const { lyricsFont, keepAwake, plainLyrics } = usePreferences();
  const lyrics = useQuery({
    queryKey: ["lyrics", trackId],
    queryFn: () => fetchLyrics(trackId),
  });
  const track = useQuery({
    queryKey: ["library", "track", trackId],
    queryFn: () => fetchTrack(trackId),
  });
  const lines = lyrics.data?.lines ?? [];
  const synced = lyrics.data?.synced ?? false;
  const follows = synced && !plainLyrics;
  const active = usePlayer((state) => (follows ? currentLine(lines, state.position * 1000) : -1));
  const playing = usePlayer((state) => state.playing);
  const list = useRef<HTMLDivElement>(null);
  useWakeLock(keepAwake && playing && lines.length > 0);

  useEffect(() => {
    const calm = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    const line = list.current?.children[active];
    line?.scrollIntoView({ block: "center", behavior: calm ? "instant" : "smooth" });
  }, [active]);

  const colour = (index: number) => {
    if (index === active) return "bg-band font-bold text-fg";
    // The line before stays readable for whoever is a little late.
    return index < active - 1 ? "text-fg/45" : "text-fg/75";
  };

  return (
    <section aria-label="Lyrics" className="flex h-full min-h-0 flex-col">
      <header className="mb-2 flex items-center gap-1 pl-2.5">
        {synced ? (
          <label className="relative mr-auto inline-flex items-center text-[13px] font-semibold has-focus-visible:outline-2">
            <select
              aria-label="Kind of Lyrics"
              className="field-sizing-content min-h-10 cursor-pointer appearance-none bg-transparent pr-6 focus:outline-none [&>option]:bg-surface"
              value={plainLyrics ? "plain" : "synced"}
              onChange={(event) =>
                setPreferences({ plainLyrics: event.currentTarget.value === "plain" })
              }
            >
              <option value="synced">Synced Lyrics (LRC)</option>
              <option value="plain">Plain Text</option>
            </select>
            <LuChevronDown className="pointer-events-none absolute right-0 text-base" aria-hidden />
          </label>
        ) : (
          <h2 className="mr-auto text-[13px] font-semibold">Lyrics</h2>
        )}
        {track.data?.changeable && (
          <Link
            to={path.lyrics(trackId)}
            className="icon-button"
            aria-label="Edit Lyrics"
            title="Edit Lyrics"
          >
            <LuPencil />
          </Link>
        )}
        <button
          type="button"
          className="icon-button text-fg! aria-[pressed=false]:opacity-45"
          aria-label="Keep the Screen On"
          title="Keep the Screen On"
          aria-pressed={keepAwake}
          onClick={() => setPreferences({ keepAwake: !keepAwake })}
        >
          <LuCircleCheck />
        </button>
        <button
          type="button"
          className="icon-button"
          aria-label="Change the Font"
          title="Change the Font"
          onClick={() => setPreferences({ lyricsFont: lyricsFont === "serif" ? "sans" : "serif" })}
        >
          <MdTextFields />
        </button>
        <button
          type="button"
          className="icon-button"
          aria-label="Close Lyrics"
          title="Close Lyrics"
          onClick={() => setPreferences({ showLyrics: false })}
        >
          <LuX />
        </button>
      </header>
      <div className="min-h-0 flex-1 overflow-y-auto">
        <Loaded of={lyrics} empty={lines.length === 0 && "There are no lyrics for this song."}>
          <div
            ref={list}
            className={`flex flex-col text-center text-[22px] leading-snug lg:text-2xl ${lyricsFont === "serif" ? "font-serif" : ""}`}
          >
            {lines.map(({ startMs, text }, index) => {
              const key = `${index}-${startMs}`;
              return startMs === null || !follows ? (
                <p key={key} className="min-h-6 px-2 py-1.5 text-fg/85 lg:px-3">
                  {text}
                </p>
              ) : (
                <button
                  key={key}
                  type="button"
                  onClick={() => seek(startMs / 1000)}
                  aria-current={index === active || undefined}
                  className={`px-2 py-1.5 hover:text-fg lg:px-3 ${colour(index)}`}
                >
                  {text || "♪"}
                </button>
              );
            })}
          </div>
        </Loaded>
      </div>
    </section>
  );
};
