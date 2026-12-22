import { closeDialog, openDialog } from "@web/components/Shell/openDialogs";
import { useFavourite } from "@web/hooks/useFavourite";
import { seekBy, skipNext, skipPrevious, togglePlay, usePlayer } from "@web/player/player";
import { current } from "@web/player/queue";
import { setPreferences, usePreferences } from "@web/preferences";
import path from "@web/routes/path";
import { useEffect, useRef } from "react";
import { useNavigate } from "react-router-dom";

const SEEK_SECONDS = 10;
/** The second key of a pair such as G and P has to follow within this time. */
const PAIR_MS = 1500;

const PLACES: Record<string, string> = {
  p: path.playing,
  q: path.queue,
  l: path.playlists,
  a: path.albums,
  r: path.artists,
  f: path.folders,
  s: path.songs,
};

/** Whether the key belongs to what has the focus: typing, a slider, or a button and the space bar. */
function isTaken({ key, target }: KeyboardEvent): boolean {
  if (document.querySelector("dialog[open]") || document.querySelector(":popover-open"))
    return true;
  if (!(target instanceof HTMLElement)) return false;
  if (target.closest("input:not([type=checkbox]), textarea, select, [contenteditable]"))
    return true;
  return key === " " && target.closest("button, a, input, [role=menuitem]") !== null;
}

function isSearchKey({ ctrlKey, metaKey, key }: KeyboardEvent): boolean {
  return (ctrlKey || metaKey) && key.toLowerCase() === "k";
}

/** The keys of the whole app. `ShortcutsDialog` lists them. */
export function useShortcuts(): void {
  const navigate = useNavigate();
  const trackId = usePlayer((state) => current(state.queue)?.track.id);
  const { showLyrics } = usePreferences();
  const favourite = useFavourite(trackId);
  const pairSince = useRef(0);

  useEffect(() => {
    const ofTrack = (name: "playlist" | "edit") => () => {
      if (trackId) openDialog({ name, trackId });
    };
    const actions: Record<string, () => void> = {
      " ": togglePlay,
      N: skipNext,
      P: skipPrevious,
      ArrowLeft: () => seekBy(-SEEK_SECONDS),
      ArrowRight: () => seekBy(SEEK_SECONDS),
      "?": () => openDialog({ name: "shortcuts" }),
      g: () => {
        pairSince.current = Date.now();
      },
      l: () => {
        setPreferences({ showLyrics: window.location.pathname !== path.playing || !showLyrics });
        navigate(path.playing);
      },
      L: ofTrack("playlist"),
      e: ofTrack("edit"),
      f: favourite.toggle,
    };
    const search = () => {
      closeDialog();
      const box = document.querySelector<HTMLInputElement>("[data-search]");
      if (box?.offsetParent) box.focus();
      else navigate(path.search);
    };
    /** What the key does, if anything. */
    const find = (event: KeyboardEvent): (() => void) | undefined => {
      if (isSearchKey(event)) return search;
      if (event.ctrlKey || event.metaKey || event.altKey || isTaken(event)) return undefined;
      const isPaired = Date.now() - pairSince.current < PAIR_MS;
      pairSince.current = 0;
      const place = isPaired && PLACES[event.key];
      return place ? () => navigate(place) : actions[event.key];
    };
    const press = (event: KeyboardEvent) => {
      const action = event.defaultPrevented ? undefined : find(event);
      if (!action) return;
      event.preventDefault();
      action();
    };
    window.addEventListener("keydown", press);
    return () => window.removeEventListener("keydown", press);
  }, [navigate, trackId, showLyrics, favourite.toggle]);
}
