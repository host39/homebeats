import { fetchArtists } from "@web/api/library";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { Panes } from "@web/components/Layout/Panes";
import { ArtistList } from "@web/components/Library/ArtistList";
import { ListHeader } from "@web/components/Library/ListHeader";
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
      <ListHeader title="Artists" detail={!artists.isPending && plural(artists.total, "Artist")} />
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
