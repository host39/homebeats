import type { PlaylistResponse } from "@homebeats/contracts";
import { useQuery } from "@tanstack/react-query";
import { fetchAlbums, WHOLE } from "@web/api/library";
import { addToPlaylist, fetchEntries, fetchPlaylists, removeEntry } from "@web/api/playlists";
import { Artwork } from "@web/components/Artwork/Artwork";
import { openDialog } from "@web/components/Shell/openDialogs";
import { clock, length, plural } from "@web/format";
import { FAVOURITES } from "@web/hooks/useFavourite";
import { useMutate } from "@web/hooks/useMutate";
import { useReorder } from "@web/hooks/useReorder";
import { moveQueueItem, playQueueItem, playTracks, usePlayer } from "@web/player/player";
import type { PlayerTrack } from "@web/player/queue";
import path from "@web/routes/path";
import type { FC, ReactNode } from "react";
import { LuCheck, LuEqual, LuPlus } from "react-icons/lu";
import { MdPlayArrow, MdVolumeDown } from "react-icons/md";
import { TbPlaylistAdd } from "react-icons/tb";
import { Link } from "react-router-dom";

const SONGS = 6;
const PLAYLISTS = 4;
const ALBUMS = 3;

const Card: FC<{ title: string; link: ReactNode; children: ReactNode }> = ({
  title,
  link,
  children,
}) => (
  <section className="card" aria-label={title}>
    <div className="mb-1 flex min-h-7 items-center justify-between gap-3">
      <h2 className="truncate text-[15px] font-bold">{title}</h2>
      <span className="shrink-0 text-[13px] font-semibold text-accent-text">{link}</span>
    </div>
    {children}
  </section>
);

/** What Now Playing shows beside the song in a large window. */
export const Cards: FC<{ track: PlayerTrack }> = ({ track }) => (
  <>
    <UpNext />
    <Playlists trackId={track.id} />
    <MoreByArtist track={track} />
  </>
);

const UpNext: FC = () => {
  const { items, index } = usePlayer((state) => state.queue);
  const place = usePlayer(
    ({ queues, openQueue }) => queues.findIndex(({ id }) => id === openQueue) + 1
  );
  const drag = useReorder((from, to) => moveQueueItem(from, to));
  const total = items.reduce((sum, item) => sum + item.track.durationMs, 0);
  const about = [`Queue ${place}`, plural(items.length, "Song"), length(total)].join(" · ");
  return (
    <Card title="Up Next" link={<Link to={path.queue}>{about}</Link>}>
      <ol>
        {items.slice(index, index + 1 + SONGS).map(({ key, track }, ahead) => (
          <li
            key={key}
            className="flex items-center rounded-md hover:bg-fg/5"
            {...drag(index + ahead)}
          >
            <button
              type="button"
              aria-current={ahead === 0 || undefined}
              className="group flex min-w-0 flex-1 items-center gap-2.5 py-1.75 text-left"
              onClick={() => playQueueItem(index + ahead)}
            >
              <span className="flex w-7.5 shrink-0 justify-center text-xs text-muted tabular-nums">
                {ahead === 0 ? (
                  <MdVolumeDown className="text-base text-accent-text" aria-label="Playing" />
                ) : (
                  ahead
                )}
              </span>
              <Artwork of="tracks" id={track.id} size={36} className="size-8.5" />
              <span className="min-w-0 flex-1">
                <span className="block truncate text-[13px] font-semibold group-aria-[current]:text-accent-text">
                  {track.title}
                </span>
                <span className="block truncate text-xs text-muted">{track.artist}</span>
              </span>
              <span className="text-xs text-muted tabular-nums">
                {clock(track.durationMs / 1000)}
              </span>
            </button>
            <LuEqual className="mx-2 shrink-0 cursor-grab text-base text-muted" aria-hidden />
          </li>
        ))}
      </ol>
    </Card>
  );
};

const Playlists: FC<{ trackId: string }> = ({ trackId }) => {
  const playlists = useQuery({ queryKey: ["playlists"], queryFn: fetchPlaylists });
  // The heart stands for that one.
  const shown = playlists.data?.filter(({ name }) => name !== FAVOURITES).slice(0, PLAYLISTS);
  return (
    <Card
      title="Your Playlists"
      link={
        <button type="button" onClick={() => openDialog({ name: "newPlaylist" })}>
          New Playlist
        </button>
      }
    >
      <ul>
        {shown?.map((playlist) => (
          <PlaylistRow key={playlist.id} playlist={playlist} trackId={trackId} />
        ))}
      </ul>
    </Card>
  );
};

const PlaylistRow: FC<{ playlist: PlaylistResponse; trackId: string }> = ({
  playlist: { id, name, trackCount },
  trackId,
}) => {
  const entries = useQuery({
    queryKey: ["playlists", id, "entries"],
    queryFn: () => fetchEntries(id),
  });
  const places = entries.data?.filter(({ track }) => track.id === trackId) ?? [];
  const has = places.length > 0;
  const toggle = useMutate(async () => {
    if (!has) await addToPlaylist(id, [trackId]);
    else for (const place of places) await removeEntry(id, place.id);
  }, ["playlists"]);
  const label = has ? `Remove From ${name}` : `Add to ${name}`;
  return (
    <li className="flex items-center rounded-md hover:bg-fg/5">
      <Link to={path.playlist(id)} className="flex min-w-0 flex-1 items-center gap-3 py-1.25">
        <TbPlaylistAdd className="ml-3.5 shrink-0 text-lg text-muted" aria-hidden />
        <span className="min-w-0">
          <span className="block truncate text-[13px] font-semibold">{name}</span>
          <span className="block text-xs text-muted">
            {plural(trackCount, "Song")}
            {has && " · Has This Song"}
          </span>
        </span>
      </Link>
      <button
        type="button"
        className="icon-button text-base"
        aria-label={label}
        title={label}
        disabled={!entries.data || toggle.isPending}
        onClick={() => toggle.mutate(undefined)}
      >
        {has ? <LuCheck /> : <LuPlus />}
      </button>
      <button
        type="button"
        className="icon-button"
        aria-label={`Play ${name}`}
        title={`Play ${name}`}
        disabled={!entries.data?.length}
        onClick={() => playTracks(entries.data?.map(({ track }) => track) ?? [])}
      >
        <MdPlayArrow />
      </button>
    </li>
  );
};

const MoreByArtist: FC<{ track: PlayerTrack }> = ({ track: { artist, artistId } }) => {
  const filter = { artistId, ...WHOLE };
  const albums = useQuery({
    queryKey: ["library", "albums", filter],
    queryFn: () => fetchAlbums(filter),
  });
  if (!albums.data?.items.length) return null;
  return (
    <Card title={`More by ${artist}`} link={<Link to={path.artist(artistId)}>Artist</Link>}>
      <ul className="mt-1 grid grid-cols-3 gap-3.5">
        {albums.data.items.slice(0, ALBUMS).map(({ id, title, year }) => (
          <li key={id} className="min-w-0">
            <Link to={path.album(id)}>
              <Artwork of="albums" id={id} size={160} className="w-full" />
              <span className="mt-1.5 block truncate text-xs font-semibold">{title}</span>
              <span className="block text-xs text-muted">{year}</span>
            </Link>
          </li>
        ))}
      </ul>
    </Card>
  );
};
