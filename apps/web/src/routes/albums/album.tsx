import { useQuery } from "@tanstack/react-query";
import { fetchAlbum, fetchTracks, WHOLE } from "@web/api/library";
import { Artwork } from "@web/components/Artwork/Artwork";
import Button from "@web/components/Button/Button";
import { Dialog } from "@web/components/Dialog/Dialog";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { AlbumCover } from "@web/components/Library/AlbumCover";
import { BackButton } from "@web/components/Library/ListHeader";
import { PlayAll, ShuffleAll } from "@web/components/Library/PlayButtons";
import { Menu, type MenuItem } from "@web/components/Menu/Menu";
import { notify } from "@web/components/Shell/Notices";
import { openDialog } from "@web/components/Shell/openDialogs";
import { Loaded } from "@web/components/Suspense/Loaded";
import { AddToPlaylist } from "@web/components/Tracks/AddToPlaylist";
import { ShareDialog } from "@web/components/Tracks/ShareDialog";
import { rows, TrackList } from "@web/components/Tracks/TrackList";
import { fileFormat, length, plural } from "@web/format";
import { useKeep, useKeptTracks } from "@web/hooks/useKeep";
import { enqueue, usePlayer } from "@web/player/player";
import { current } from "@web/player/queue";
import path from "@web/routes/path";
import { type FC, useState } from "react";
import { LuArrowRight, LuImage, LuList, LuPencil } from "react-icons/lu";
import { TbPlaylist, TbPlaylistAdd } from "react-icons/tb";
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

  const kept = useKeptTracks();
  const isKept = songs.length > 0 && songs.every((track) => kept.has(track.id));
  const formats = [...new Set(songs.map(fileFormat))];
  // The song that plays, or the first one. Its menu edits any other.
  const playingId = usePlayer((state) => current(state.queue)?.track.id);
  const edited = songs.find((track) => track.id === playingId) ?? songs[0];

  const addToQueue = () => {
    enqueue(songs, "last");
    notify("Added to the queue");
  };
  const editMany = () => navigate(path.edit("album", id));
  const editTags = () => edited && openDialog({ name: "edit", trackId: edited.id });
  const menu: MenuItem[] = [
    { label: "Add to Queue", icon: <TbPlaylist />, action: addToQueue, className: "lg:hidden" },
    { label: "Add to Playlist", icon: <TbPlaylistAdd />, action: () => setOpen("playlist") },
    { label: "Send Album", icon: <LuArrowRight />, action: () => setOpen("share") },
    ...keep("albums", id),
  ];
  if (changeable) {
    menu.push(
      { label: "Edit Many", icon: <LuList />, action: editMany, className: "lg:hidden" },
      { label: "Change Cover", icon: <LuImage />, action: () => setOpen("cover") }
    );
  }

  return (
    <Loaded of={query}>
      {album && (
        <>
          <PageTitle page={album.title} />
          <div className="-mx-2 -mt-2 mb-2 flex items-center lg:hidden">
            <BackButton to={path.albums} className="mr-auto ml-0" />
            {changeable && (
              <button
                type="button"
                className="icon-button"
                aria-label="Edit Tags"
                onClick={editTags}
              >
                <LuPencil />
              </button>
            )}
            <Menu label={`More for ${album.title}`} items={menu} />
          </div>
          <header className="mb-4 flex items-center gap-4 lg:items-start lg:gap-6">
            <BackButton to={path.albums} className="max-lg:hidden" />
            <Artwork of="albums" id={id} size={180} className="size-30 lg:size-45" />
            <div className="min-w-0 lg:self-end">
              <p className="hidden text-xs font-semibold text-muted lg:block">Album</p>
              <h1 className="text-xl leading-tight font-bold lg:mt-1 lg:text-[32px]">
                {album.title}
              </h1>
              <p className="mt-1.5 text-[13px] text-muted lg:mt-2.5">
                <Link className="hover:underline" to={path.artist(album.artistId)}>
                  {album.artist}
                </Link>
                {album.year && ` · ${album.year}`} · {plural(album.trackCount, "Song")}
                <span className="max-lg:hidden">
                  , {length(album.durationMs)}
                  {formats.length === 1 && ` · ${formats[0]}`}
                  {isKept && " · Downloaded"}
                </span>
              </p>
              <div className="mt-3 flex flex-wrap items-center gap-2 lg:mt-4">
                <PlayAll tracks={songs} />
                <ShuffleAll tracks={songs} />
                <Button className="max-lg:hidden" onClick={addToQueue}>
                  <TbPlaylistAdd aria-hidden />
                  Add to Queue
                </Button>
                {changeable && (
                  <>
                    <Button className="max-lg:hidden" onClick={editTags}>
                      <LuPencil aria-hidden />
                      Edit Tags
                    </Button>
                    <Button className="max-lg:hidden" onClick={editMany}>
                      <LuList aria-hidden />
                      Edit Many
                    </Button>
                  </>
                )}
                <div className="max-lg:hidden">
                  <Menu label={`Actions for ${album.title}`} items={menu} />
                </div>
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
                  showKept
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
            <ShareDialog
              kind="album"
              id={id}
              name={album.title}
              detail={`${album.artist} · ${plural(album.trackCount, "Song")}`}
              onClose={() => setOpen(null)}
            />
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
