import { useQuery } from "@tanstack/react-query";
import { fetchAlbum, fetchTracks, WHOLE } from "@web/api/library";
import { Artwork } from "@web/components/Artwork/Artwork";
import Button from "@web/components/Button/Button";
import { Dialog } from "@web/components/Dialog/Dialog";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { AlbumCover } from "@web/components/Library/AlbumCover";
import { BackButton } from "@web/components/Library/ListHeader";
import { PlayButtons } from "@web/components/Library/PlayButtons";
import { Menu, type MenuItem } from "@web/components/Menu/Menu";
import { notify } from "@web/components/Shell/Notices";
import { Loaded } from "@web/components/Suspense/Loaded";
import { AddToPlaylist } from "@web/components/Tracks/AddToPlaylist";
import { ShareDialog } from "@web/components/Tracks/ShareDialog";
import { rows, TrackList } from "@web/components/Tracks/TrackList";
import { length, plural } from "@web/format";
import { useKeep } from "@web/hooks/useKeep";
import { enqueue } from "@web/player/player";
import path from "@web/routes/path";
import { type FC, useState } from "react";
import { LuImage, LuListEnd, LuListPlus, LuPencil, LuShare2 } from "react-icons/lu";
import { Link, useNavigate, useParams } from "react-router-dom";

const AlbumPage: FC = () => {
  const { id = "" } = useParams();
  const navigate = useNavigate();
  const keep = useKeep();
  const [open, setOpen] = useState<"playlist" | "share" | "cover" | null>(null);
  const query = useQuery({ queryKey: ["library", "album", id], queryFn: () => fetchAlbum(id) });
  const tracks = useQuery({
    queryKey: ["library", "album", id, "tracks"],
    queryFn: () => fetchTracks({ albumId: id, ...WHOLE }),
  });
  const songs = tracks.data?.items ?? [];
  const discs = [...new Set(songs.map((track) => track.discNumber ?? 1))];
  const album = query.data;
  const changeable = songs.some((track) => track.changeable);

  const menu: MenuItem[] = [
    {
      label: "Add to Queue",
      icon: <LuListEnd />,
      action: () => {
        enqueue(songs, "last");
        notify("Added to the queue");
      },
    },
    { label: "Add to Playlist", icon: <LuListPlus />, action: () => setOpen("playlist") },
    { label: "Share Album", icon: <LuShare2 />, action: () => setOpen("share") },
    ...keep("albums", id),
  ];
  if (changeable) {
    menu.push({ label: "Change Cover", icon: <LuImage />, action: () => setOpen("cover") });
  }

  return (
    <Loaded of={query}>
      {album && (
        <>
          <PageTitle page={album.title} />
          <BackButton to={path.albums} className="mb-1" />
          <header className="mb-5 flex items-center gap-4 sm:gap-6">
            <Artwork of="albums" id={id} size={180} className="size-30 sm:size-45" />
            <div className="min-w-0">
              <p className="hidden text-xs font-semibold text-muted sm:block">Album</p>
              <h1 className="text-xl leading-tight font-bold sm:text-[28px]">{album.title}</h1>
              <p className="mt-1.5 text-[13px] text-muted">
                <Link
                  className="font-semibold text-fg hover:underline"
                  to={path.artist(album.artistId)}
                >
                  {album.artist}
                </Link>
                {[
                  album.year,
                  album.genre,
                  plural(album.trackCount, "Song"),
                  length(album.durationMs),
                ]
                  .filter(Boolean)
                  .map((fact) => ` · ${fact}`)}
              </p>
              <div className="mt-3 flex flex-wrap items-center gap-2">
                <PlayButtons tracks={songs} />
                {changeable && (
                  <Button onClick={() => navigate(path.edit("album", id))}>
                    <LuPencil aria-hidden />
                    Edit Tags
                  </Button>
                )}
                <Menu label={`Actions for ${album.title}`} items={menu} />
              </div>
            </div>
          </header>
          <Loaded of={tracks}>
            {discs.map((disc) => (
              <section key={disc} className="mb-6">
                {discs.length > 1 && <h2 className="section-heading mb-1 px-2">Disc {disc}</h2>}
                <TrackList
                  lead="number"
                  columns={["artist"]}
                  rows={rows(songs.filter((track) => (track.discNumber ?? 1) === disc))}
                />
              </section>
            ))}
          </Loaded>
          {open === "playlist" && (
            <AddToPlaylist
              trackIds={songs.map((track) => track.id)}
              onClose={() => setOpen(null)}
            />
          )}
          {open === "share" && (
            <ShareDialog kind="album" id={id} name={album.title} onClose={() => setOpen(null)} />
          )}
          {open === "cover" && (
            <Dialog title="Change Cover" onClose={() => setOpen(null)}>
              <AlbumCover id={id} />
            </Dialog>
          )}
        </>
      )}
    </Loaded>
  );
};

export default AlbumPage;
