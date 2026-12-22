import "@web/assets/styles/main.css";
import { RequireSession } from "@web/components/Auth/RequireSession";
import { RequireServer } from "@web/components/Device/RequireServer";
import { Shell } from "@web/components/Shell/Shell";
import { TAB_PLACES } from "@web/components/Shell/tabs";
import { usePlayer } from "@web/player/player";
import { usePreferences } from "@web/preferences";
import AlbumPage from "@web/routes/albums/album";
import AlbumsPage from "@web/routes/albums/page";
import ArtistsPage from "@web/routes/artists/page";
import EditPage from "@web/routes/edit/page";
import EnrollPage from "@web/routes/enroll/page";
import FoldersPage from "@web/routes/folders/page";
import HistoryPage from "@web/routes/history/page";
import LyricsPage from "@web/routes/lyrics/page";
import NotFoundPage from "@web/routes/not-found/page";
import path from "@web/routes/path";
import PlayingPage from "@web/routes/playing/page";
import PlaylistsPage from "@web/routes/playlists/page";
import QueuePage from "@web/routes/queue/page";
import SearchPage from "@web/routes/search/page";
import SettingsPage from "@web/routes/settings/page";
import SharedPage from "@web/routes/shared/page";
import SignInPage from "@web/routes/sign-in/page";
import SongsPage from "@web/routes/songs/page";
import type { FC } from "react";
import { Navigate, Route, Routes } from "react-router-dom";

/** The tab from the settings. The player's own tabs have nothing to show without a queue. */
const Start: FC = () => {
  const { openOn } = usePreferences();
  const isQuiet = usePlayer((state) => state.queue.items.length === 0);
  const needsMusic = openOn === "playing" || openOn === "queue";
  return <Navigate to={isQuiet && needsMusic ? path.albums : TAB_PLACES[openOn].to} replace />;
};

export function AppRouter() {
  return (
    <Routes>
      <Route path={path.enroll} element={<EnrollPage />} />
      <Route path={path.shared} element={<SharedPage />} />
      <Route element={<RequireServer />}>
        <Route path={path.signIn} element={<SignInPage />} />
        <Route element={<RequireSession />}>
          <Route path={path.home} element={<Start />} />
          <Route element={<Shell />}>
            <Route path={path.queue} element={<QueuePage />} />
            <Route path={path.playing} element={<PlayingPage />} />
            <Route path={path.playlist(":id?")} element={<PlaylistsPage />} />
            <Route path={path.albums} element={<AlbumsPage />} />
            <Route path={path.album(":id")} element={<AlbumPage />} />
            <Route path={path.artist(":id?")} element={<ArtistsPage />} />
            <Route path={path.folders} element={<FoldersPage />} />
            <Route path={path.songs} element={<SongsPage />} />
            <Route path={path.lyrics(":id")} element={<LyricsPage />} />
            <Route path="/edit" element={<EditPage />} />
            <Route path={path.search} element={<SearchPage />} />
            <Route path={path.history} element={<HistoryPage />} />
            <Route path={path.settings(":section?")} element={<SettingsPage />} />
          </Route>
        </Route>
      </Route>
      <Route path={path.notFound} element={<NotFoundPage />} />
    </Routes>
  );
}
