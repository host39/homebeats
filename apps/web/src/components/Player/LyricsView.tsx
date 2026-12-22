import { useQuery } from "@tanstack/react-query";
import { fetchLyrics, fetchTrack } from "@web/api/library";
import { Loaded } from "@web/components/Suspense/Loaded";
import { useWakeLock } from "@web/hooks/useWakeLock";
import { seek, usePlayer } from "@web/player/player";
import { setPreferences, usePreferences } from "@web/preferences";
import path from "@web/routes/path";
import { type FC, useEffect, useRef } from "react";
import { LuPencil, LuType, LuX } from "react-icons/lu";
import { Link } from "react-router-dom";

type Line = { startMs: number | null; text: string };

/** The last line that has started, or `-1` before the first. */
function currentLine(lines: Line[], positionMs: number): number {
  return lines.findLastIndex((line) => line.startMs !== null && line.startMs <= positionMs);
}

/** The words of the current song. With times, they follow the music and take a click. */
export const LyricsView: FC<{ trackId: string }> = ({ trackId }) => {
  const { lyricsFont, keepAwake } = usePreferences();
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
  const active = usePlayer((state) => (synced ? currentLine(lines, state.position * 1000) : -1));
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
    return index < active ? "text-fg/45" : "text-fg/75";
  };

  return (
    <section aria-label="Lyrics" className="flex h-full min-h-0 flex-col">
      <header className="flex items-center gap-1 pl-2">
        <h2 className="mr-auto text-[13px] font-semibold">{synced ? "Synced Lyrics" : "Lyrics"}</h2>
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
          className="icon-button"
          aria-label="Change the Font"
          title="Change the Font"
          onClick={() => setPreferences({ lyricsFont: lyricsFont === "serif" ? "sans" : "serif" })}
        >
          <LuType />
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
            className={`flex flex-col py-2 text-center text-xl leading-snug lg:text-[28px] ${lyricsFont === "serif" ? "font-serif" : ""}`}
          >
            {lines.map(({ startMs, text }, index) => {
              const key = `${index}-${startMs}`;
              return startMs === null ? (
                <p key={key} className="min-h-6 px-3 py-1 lg:py-2">
                  {text}
                </p>
              ) : (
                <button
                  key={key}
                  type="button"
                  onClick={() => seek(startMs / 1000)}
                  aria-current={index === active || undefined}
                  className={`px-3 py-1 hover:text-fg lg:py-2 ${colour(index)}`}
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
