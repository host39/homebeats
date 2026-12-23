import { useQuery } from "@tanstack/react-query";
import { fetchAlbums, fetchArtist, fetchTracks, WHOLE } from "@web/api/library";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { AlbumGrid } from "@web/components/Library/AlbumGrid";
import { BackButton } from "@web/components/Library/ListHeader";
import { PlayAll, ShuffleAll } from "@web/components/Library/PlayButtons";
import { Menu } from "@web/components/Menu/Menu";
import { Loaded } from "@web/components/Suspense/Loaded";
import { rows, TrackList } from "@web/components/Tracks/TrackList";
import { plural } from "@web/format";
import { useKeep } from "@web/hooks/useKeep";
import path from "@web/routes/path";
import type { FC } from "react";

export const ArtistView: FC<{ id: string }> = ({ id }) => {
  const artist = useQuery({
    queryKey: ["library", "artist", id],
    queryFn: () => fetchArtist(id),
  });
  const albums = useQuery({
    queryKey: ["library", "artist", id, "albums"],
    queryFn: () => fetchAlbums({ artistId: id, order: "year", ...WHOLE }),
  });
  const tracks = useQuery({
    queryKey: ["library", "artist", id, "tracks"],
    queryFn: () => fetchTracks({ artistId: id, ...WHOLE }),
  });
  const keeping = useKeep()("artists", artist.data?.name ?? "");
  const songs = tracks.data?.items ?? [];
  return (
    <Loaded of={artist}>
      {artist.data && (
        <>
          <PageTitle page={artist.data.name} />
          <header className="mb-4 flex flex-wrap items-center gap-2 max-sm:gap-y-3">
            <BackButton to={path.artists} className="mr-0 xl:hidden" />
            <div className="mr-auto min-w-0 max-sm:flex-1">
              <h1 className="page-heading xl:text-[28px]">{artist.data.name}</h1>
              <p className="mt-1 text-[13px] text-muted">
                {plural(artist.data.albumCount, "Album")} · {plural(artist.data.trackCount, "Song")}
              </p>
            </div>
            <div className="flex gap-2 max-sm:order-last max-sm:w-full max-sm:flex-row-reverse max-sm:justify-end">
              <ShuffleAll tracks={songs} />
              <PlayAll tracks={songs} label="Play All" />
            </div>
            {keeping.length > 0 && (
              <Menu label={`Actions for ${artist.data.name}`} items={keeping} />
            )}
          </header>
          {albums.data && albums.data.items.length > 0 && (
            <section className="mb-6" aria-label="Albums">
              <AlbumGrid albums={albums.data.items} songs />
            </section>
          )}
          <h2 className="section-heading mb-1">Songs</h2>
          <Loaded of={tracks}>
            <TrackList lead="place" columns={["album"]} rows={rows(songs)} />
          </Loaded>
        </>
      )}
    </Loaded>
  );
};
