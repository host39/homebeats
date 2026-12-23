import { useQuery } from "@tanstack/react-query";
import { fetchAlbums, fetchLibrary } from "@web/api/library";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { AlbumGrid } from "@web/components/Library/AlbumGrid";
import { Filters, useFilters } from "@web/components/Library/Filters";
import { LibraryButtons } from "@web/components/Library/LibraryButtons";
import { ListHeader } from "@web/components/Library/ListHeader";
import { OrderSelect, useOrder } from "@web/components/Library/OrderSelect";
import { Loaded } from "@web/components/Suspense/Loaded";
import { plural } from "@web/format";
import { usePages } from "@web/hooks/usePages";
import type { FC } from "react";

const ORDERS = { title: "A to Z", artist: "Artist", added: "Date Added", year: "Year" };

const AlbumsPage: FC = () => {
  const { artistId, year, kept, isOn } = useFilters();
  const filter = { order: useOrder(ORDERS), artistId, year, kept };
  const albums = usePages(["library", "albums", "pages", filter], (page) =>
    fetchAlbums({ ...filter, ...page })
  );
  const library = useQuery({ queryKey: ["library", "summary"], queryFn: fetchLibrary });
  const counts = isOn
    ? !albums.isPending && plural(albums.total, "Album")
    : library.data &&
      `${plural(library.data.albumCount, "Album")} · ${plural(library.data.trackCount, "Song")}`;
  return (
    <>
      <PageTitle page="Albums" />
      <ListHeader title="Albums" detail={counts} top>
        <LibraryButtons />
      </ListHeader>
      <div className="mb-3.5 flex flex-wrap items-center gap-2">
        <OrderSelect orders={ORDERS} />
        <Filters of="albums" />
      </div>
      <Loaded
        of={albums}
        empty={
          albums.total === 0 &&
          (isOn ? "No album fits these filters." : "There are no albums yet. Add music to start.")
        }
      >
        <AlbumGrid albums={albums.items} />
        <div ref={albums.more} />
      </Loaded>
    </>
  );
};

export default AlbumsPage;
