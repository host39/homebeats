import { fetchArtists } from "@web/api/library";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { Panes } from "@web/components/Layout/Panes";
import { ArtistList } from "@web/components/Library/ArtistList";
import { Loaded } from "@web/components/Suspense/Loaded";
import { plural } from "@web/format";
import { usePages } from "@web/hooks/usePages";
import { ArtistView } from "@web/routes/artists/artist";
import type { FC } from "react";
import { useParams } from "react-router-dom";

const ArtistsPage: FC = () => {
  const { id } = useParams();
  const artists = usePages(["library", "artists"], fetchArtists);
  const list = (
    <>
      <h1 className="page-heading max-xl:sr-only">Artists</h1>
      <p className="mb-2 min-h-5 text-xs text-muted xl:mt-1">
        {!artists.isPending && plural(artists.total, "Artist")}
      </p>
      <Loaded of={artists} empty={artists.total === 0 && "There are no artists yet."}>
        <ArtistList artists={artists.items} />
        <div ref={artists.more} />
      </Loaded>
    </>
  );
  return (
    <>
      <PageTitle page="Artists" />
      <Panes list={list} hint="Pick an artist from the list.">
        {id && <ArtistView key={id} id={id} />}
      </Panes>
    </>
  );
};

export default ArtistsPage;
