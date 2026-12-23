import { Artwork } from "@web/components/Artwork/Artwork";
import { NowPlayingText, Progress, SongActions, Transport } from "@web/components/Player/Controls";
import { clock, plural } from "@web/format";
import { playQueueItem, usePlayer } from "@web/player/player";
import { current } from "@web/player/queue";
import path from "@web/routes/path";
import type { FC } from "react";
import { Link } from "react-router-dom";

const SHOWN = 3;

/** The player beside every screen. Small windows have the `MiniPlayer` in its place. */
export const PlayerPanel: FC = () => {
  const queue = usePlayer((state) => state.queue);
  const track = current(queue)?.track;
  if (!track) return null;
  const from = queue.index + 1;
  const next = queue.items.slice(from, from + SHOWN);
  return (
    <aside
      aria-label="Player"
      className="hidden w-[330px] shrink-0 flex-col items-center gap-4 overflow-y-auto bg-tint px-7 py-5.5 lg:flex xl:w-96"
    >
      <Artwork of="tracks" id={track.id} size={336} className="w-full" />
      <NowPlayingText track={track} />
      <SongActions track={track} />
      <Progress />
      <Transport />
      <section
        className="hidden w-full border-t border-tint-line pt-2.5 xl:block"
        aria-label="Up Next"
      >
        <div className="mb-1.5 flex items-center justify-between text-[13px] font-semibold">
          <h2>Up Next</h2>
          <Link to={path.queue} className="text-link">
            Queue, {plural(queue.items.length, "Song")}
          </Link>
        </div>
        <ol>
          {next.map(({ key, track: { id, title, artist, durationMs } }, index) => (
            <li key={key}>
              <button
                type="button"
                className="flex w-full items-center gap-2.5 rounded py-1.25 text-left hover:bg-fg/5"
                onClick={() => playQueueItem(from + index)}
              >
                <Artwork of="tracks" id={id} size={36} className="size-9" />
                <span className="min-w-0 flex-1">
                  <span className="block truncate text-[13px] font-semibold">{title}</span>
                  <span className="block truncate text-xs text-muted">{artist}</span>
                </span>
                <span className="text-xs text-muted tabular-nums">{clock(durationMs / 1000)}</span>
              </button>
            </li>
          ))}
        </ol>
      </section>
    </aside>
  );
};
