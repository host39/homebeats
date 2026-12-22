import { useUser } from "@web/auth/session";
import { Connection } from "@web/components/Device/Connection";
import { MiniPlayer } from "@web/components/Player/MiniPlayer";
import { PlayerPanel } from "@web/components/Player/PlayerPanel";
import { Dialogs } from "@web/components/Shell/Dialogs";
import { TopBar } from "@web/components/Shell/TopBar";
import { useShortcuts } from "@web/components/Shell/useShortcuts";
import { useHistoryKeeper } from "@web/history/useHistory";
import { useScrollMemory } from "@web/hooks/useScrollMemory";
import { usePlayer } from "@web/player/player";
import { current } from "@web/player/queue";
import { useTint } from "@web/player/tint";
import path from "@web/routes/path";
import type { FC } from "react";
import { Outlet, useLocation } from "react-router-dom";

/** The tabs, the screen, and the player: beside it on large screens, below it on small ones. */
export const Shell: FC = () => {
  const { pathname } = useLocation();
  const scroller = useScrollMemory();
  const trackId = usePlayer((state) => current(state.queue)?.track.id);
  useTint(trackId);
  useShortcuts();
  useHistoryKeeper(useUser());
  // This screen is the player.
  const playing = pathname === path.playing;
  return (
    <div className="flex h-dvh flex-col pt-[env(safe-area-inset-top)]">
      <TopBar />
      <Connection />
      <div className="flex min-h-0 flex-1">
        <main
          ref={scroller}
          className={`@container min-w-0 flex-1 overflow-y-auto ${playing ? "bg-tint" : "px-4 py-4 lg:px-6"}`}
        >
          <Outlet />
        </main>
        {!playing && trackId && <PlayerPanel />}
      </div>
      {!playing && trackId && <MiniPlayer />}
      <Dialogs />
    </div>
  );
};
