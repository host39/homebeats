import { Artwork } from "@web/components/Artwork/Artwork";
import { NextButton, PlayButton } from "@web/components/Player/Controls";
import { usePlayer } from "@web/player/player";
import { current } from "@web/player/queue";
import path from "@web/routes/path";
import type { FC } from "react";
import { Link } from "react-router-dom";

/** The player below every screen of a small window. It opens the large one. */
export const MiniPlayer: FC = () => {
  const track = usePlayer((state) => current(state.queue)?.track);
  const played = usePlayer(({ position, duration }) => (duration ? position / duration : 0));
  if (!track) return null;
  return (
    <aside
      aria-label="Player"
      className="relative flex shrink-0 items-center gap-1 bg-tint px-3 pt-0.5 pb-[env(safe-area-inset-bottom)] lg:hidden"
    >
      <span
        aria-hidden
        className="absolute inset-x-0 top-0 h-0.5 origin-left bg-fg"
        style={{ transform: `scaleX(${played})` }}
      />
      <Link to={path.playing} className="flex min-w-0 flex-1 items-center gap-3 py-2.5">
        <Artwork of="tracks" id={track.id} size={44} className="size-11" />
        <span className="min-w-0">
          <span className="block truncate text-[15px] font-semibold">{track.title}</span>
          <span className="block truncate text-xs text-muted">{track.artist}</span>
        </span>
      </Link>
      <PlayButton className="size-12 text-3xl" />
      <NextButton className="size-12 text-3xl" />
    </aside>
  );
};
