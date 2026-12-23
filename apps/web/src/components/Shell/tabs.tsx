import type { TabName } from "@web/preferences";
import path from "@web/routes/path";
import type { ReactNode } from "react";
import { LuFolder, LuMusic, LuUserRound } from "react-icons/lu";
import { MdOutlineLibraryMusic, MdPerson, MdPlayCircle } from "react-icons/md";
import { TbPlaylist, TbPlaylistAdd } from "react-icons/tb";

type Tab = {
  to: string;
  label: string;
  icon: ReactNode;
  /** Only in large windows. Elsewhere it is in the menu. */
  large?: boolean;
};

const ARTISTS = (
  <>
    <LuUserRound className="hidden xl:block" />
    <MdPerson className="xl:hidden" />
  </>
);

export const TAB_PLACES: Record<TabName, Tab> = {
  queue: { to: path.queue, label: "Queue", icon: <TbPlaylist /> },
  playing: { to: path.playing, label: "Now Playing", icon: <MdPlayCircle /> },
  playlists: { to: path.playlists, label: "Playlists", icon: <TbPlaylistAdd /> },
  albums: { to: path.albums, label: "Albums", icon: <MdOutlineLibraryMusic /> },
  artists: { to: path.artists, label: "Artists", icon: ARTISTS },
  folders: { to: path.folders, label: "Folders", icon: <LuFolder /> },
  songs: { to: path.songs, label: "Songs", icon: <LuMusic />, large: true },
};
