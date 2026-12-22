import { useQuery } from "@tanstack/react-query";
import { fetchAlbums, fetchArtist, fetchTracks, WHOLE } from "@web/api/library";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { AlbumGrid } from "@web/components/Library/AlbumGrid";
import { BackButton, ListHeader } from "@web/components/Library/ListHeader";
import { PlayButtons } from "@web/components/Library/PlayButtons";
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
          <BackButton to={path.artists} className="xl:hidden" />
          <ListHeader
            title={artist.data.name}
            detail={
              tracks.data &&
              `${plural(artist.data.albumCount, "Album")} · ${plural(tracks.data.total, "Song")}`
            }
          >
            <PlayButtons tracks={songs} />
            {keeping.length > 0 && (
              <Menu label={`Actions for ${artist.data.name}`} items={keeping} />
            )}
          </ListHeader>
          {albums.data && albums.data.items.length > 0 && (
            <section className="mb-6" aria-label="Albums">
              <AlbumGrid albums={albums.data.items} />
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
