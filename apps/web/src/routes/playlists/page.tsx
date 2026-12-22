import { useQuery } from "@tanstack/react-query";
import { createPlaylist, fetchPlaylists, importPlaylist } from "@web/api/playlists";
import Button from "@web/components/Button/Button";
import { Dialog } from "@web/components/Dialog/Dialog";
import { FileButton } from "@web/components/Form/FileButton";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { Panes } from "@web/components/Layout/Panes";
import { ListHeader } from "@web/components/Library/ListHeader";
import { NameDialog } from "@web/components/Library/NameDialog";
import { Loaded } from "@web/components/Suspense/Loaded";
import { length, plural } from "@web/format";
import { FAVOURITES } from "@web/hooks/useFavourite";
import { useMutate } from "@web/hooks/useMutate";
import path from "@web/routes/path";
import { PlaylistView } from "@web/routes/playlists/playlist";
import { type FC, useState } from "react";
import { LuHeart, LuListMusic, LuPlus, LuUpload } from "react-icons/lu";
import { Link, NavLink, useNavigate, useParams } from "react-router-dom";

const PlaylistsPage: FC = () => {
  const { id } = useParams();
  const navigate = useNavigate();
  const playlists = useQuery({ queryKey: ["playlists"], queryFn: fetchPlaylists });
  const [naming, setNaming] = useState(false);
  const read = useMutate(importPlaylist, ["playlists"]);
  const result = read.data;

  const importFile = ([file]: File[]) => {
    if (!file) return;
    read.mutate(file, {
      onSuccess: ({ playlist, unmatched }) => {
        if (unmatched.length === 0) navigate(path.playlist(playlist.id));
      },
    });
  };

  const list = (
    <>
      <ListHeader
        title="Playlists"
        detail={playlists.data && plural(playlists.data.length, "Playlist")}
      />
      <div className="mb-3 flex flex-wrap gap-2">
        <Button variant="primary" onClick={() => setNaming(true)}>
          <LuPlus aria-hidden />
          New
        </Button>
        <FileButton accept=".m3u,.m3u8" disabled={read.isPending} onFiles={importFile}>
          <LuUpload aria-hidden />
          Import M3U
        </FileButton>
      </div>
      <Loaded of={playlists} empty={playlists.data?.length === 0 && "There are no playlists yet."}>
        <ul>
          {playlists.data?.map((playlist) => (
            <li key={playlist.id}>
              <NavLink to={path.playlist(playlist.id)} className="list-row min-h-14">
                <span className="flex size-10 shrink-0 items-center justify-center rounded-sm bg-canvas text-lg text-muted">
                  {playlist.name === FAVOURITES ? (
                    <LuHeart aria-hidden />
                  ) : (
                    <LuListMusic aria-hidden />
                  )}
                </span>
                <span className="min-w-0">
                  <span className="block truncate font-semibold">{playlist.name}</span>
                  <span className="block text-xs text-muted">
                    {plural(playlist.trackCount, "Song")} · {length(playlist.durationMs)}
                  </span>
                </span>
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
          onSave={async (name) => {
            const playlist = await createPlaylist(name);
            navigate(path.playlist(playlist.id));
          }}
        />
      )}
      {result && result.unmatched.length > 0 && (
        <Dialog title="Some Songs Are Missing" onClose={read.reset} wide>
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
