import { useQuery } from "@tanstack/react-query";
import { createPlaylist, fetchPlaylists, importPlaylist } from "@web/api/playlists";
import Button from "@web/components/Button/Button";
import { Dialog } from "@web/components/Dialog/Dialog";
import { FileButton } from "@web/components/Form/FileButton";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { Panes } from "@web/components/Layout/Panes";
import { NameDialog } from "@web/components/Library/NameDialog";
import { Loaded } from "@web/components/Suspense/Loaded";
import { DEVICE_URL } from "@web/config";
import { length, plural } from "@web/format";
import { FAVOURITES } from "@web/hooks/useFavourite";
import { useKeeping } from "@web/hooks/useKeep";
import { useMutate } from "@web/hooks/useMutate";
import path from "@web/routes/path";
import { PlaylistView } from "@web/routes/playlists/playlist";
import { type FC, useState } from "react";
import { LuCircleCheck, LuHeart, LuPlus } from "react-icons/lu";
import { TbPlaylistAdd } from "react-icons/tb";
import { Link, NavLink, useNavigate, useParams } from "react-router-dom";

const PlaylistsPage: FC = () => {
  const { id } = useParams();
  const navigate = useNavigate();
  const playlists = useQuery({ queryKey: ["playlists"], queryFn: fetchPlaylists });
  const { isKept } = useKeeping();
  const [naming, setNaming] = useState(false);
  const read = useMutate(importPlaylist, ["playlists"]);
  const result = read.data;

  const importFile = ([file]: File[]) => {
    if (!file) return;
    setNaming(false);
    read.mutate(file, {
      onSuccess: ({ playlist, unmatched }) => {
        if (unmatched.length === 0) navigate(path.playlist(playlist.id));
      },
    });
  };

  const list = (
    <>
      <div className="mb-3 flex items-center justify-between gap-3">
        <h1 className="page-heading max-xl:sr-only">Playlists</h1>
        <p className="text-xs text-muted xl:hidden">
          {playlists.data && plural(playlists.data.length, "Playlist")}
        </p>
        <Button onClick={() => setNaming(true)}>
          <LuPlus aria-hidden />
          <span>
            New<span className="xl:sr-only"> Playlist</span>
          </span>
        </Button>
      </div>
      <Loaded of={playlists} empty={playlists.data?.length === 0 && "There are no playlists yet."}>
        <ul>
          {playlists.data?.map((playlist) => (
            <li key={playlist.id}>
              <NavLink to={path.playlist(playlist.id)} className="list-row min-h-14 max-xl:px-0">
                <span className="flex size-10 shrink-0 items-center justify-center rounded-sm bg-canvas text-lg text-muted">
                  {playlist.name === FAVOURITES ? (
                    <LuHeart aria-hidden />
                  ) : (
                    <TbPlaylistAdd aria-hidden />
                  )}
                </span>
                <span className="min-w-0 flex-1">
                  <span className="block truncate font-semibold">{playlist.name}</span>
                  <span className="block text-xs text-muted">
                    {plural(playlist.trackCount, "Song")} · {length(playlist.durationMs)}
                  </span>
                </span>
                {DEVICE_URL && isKept("playlists", [playlist.id]) && (
                  <LuCircleCheck className="shrink-0 text-lg text-ok" aria-label="On This Device" />
                )}
              </NavLink>
            </li>
          ))}
        </ul>
      </Loaded>
    </>
  );

  return (
    <>
      <PageTitle page="Playlists" />
      <Panes list={list} hint="Pick a playlist from the list.">
        {id && <PlaylistView key={id} id={id} />}
      </Panes>
      {naming && (
        <NameDialog
          title="New Playlist"
          action="Create"
          onClose={() => setNaming(false)}
          other={
            <FileButton accept=".m3u,.m3u8" disabled={read.isPending} onFiles={importFile}>
              Import M3U
            </FileButton>
          }
          onSave={async (name) => {
            const playlist = await createPlaylist(name);
            navigate(path.playlist(playlist.id));
          }}
        />
      )}
      {result && result.unmatched.length > 0 && (
        <Dialog title="Some Songs Are Missing" onClose={read.reset} width="medium">
          <p className="text-sm text-muted">
            “{result.playlist.name}” was imported. These files are not in the library, or more than
            one song fits:
          </p>
          <ul className="my-4 max-h-80 overflow-y-auto text-sm break-all">
            {result.unmatched.map((file) => (
              <li key={file} className="py-1">
                {file}
              </li>
            ))}
          </ul>
          <Link className="text-link text-sm" to={path.playlist(result.playlist.id)}>
            Open Playlist
          </Link>
        </Dialog>
      )}
    </>
  );
};

export default PlaylistsPage;
