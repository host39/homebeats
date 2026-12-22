import type { TabName } from "@web/preferences";
import path from "@web/routes/path";
import type { ReactNode } from "react";
import {
  LuCirclePlay,
  LuFolder,
  LuLibrary,
  LuListMusic,
  LuListVideo,
  LuMusic,
  LuUserRound,
} from "react-icons/lu";

type Tab = { to: string; label: string; icon: ReactNode };

export const TAB_PLACES: Record<TabName, Tab> = {
  queue: { to: path.queue, label: "Queue", icon: <LuListVideo /> },
  playing: { to: path.playing, label: "Now Playing", icon: <LuCirclePlay /> },
  playlists: { to: path.playlists, label: "Playlists", icon: <LuListMusic /> },
  albums: { to: path.albums, label: "Albums", icon: <LuLibrary /> },
  artists: { to: path.artists, label: "Artists", icon: <LuUserRound /> },
  folders: { to: path.folders, label: "Folders", icon: <LuFolder /> },
  songs: { to: path.songs, label: "Songs", icon: <LuMusic /> },
};
