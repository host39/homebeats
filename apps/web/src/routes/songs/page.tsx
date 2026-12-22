import { fetchTracks } from "@web/api/library";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { LibraryButtons } from "@web/components/Library/LibraryButtons";
import { ListHeader } from "@web/components/Library/ListHeader";
import { OrderSelect, useOrder } from "@web/components/Library/OrderSelect";
import { Loaded } from "@web/components/Suspense/Loaded";
import { rows, TrackList } from "@web/components/Tracks/TrackList";
import { plural } from "@web/format";
import { usePages } from "@web/hooks/usePages";
import type { FC } from "react";

const ORDERS = { title: "A to Z", added: "Recently Added", album: "Album" };

const SongsPage: FC = () => {
  const order = useOrder(ORDERS);
  const tracks = usePages(["library", "tracks", order], (page) => fetchTracks({ order, ...page }));
  return (
    <>
      <PageTitle page="Songs" />
      <ListHeader title="Songs" detail={!tracks.isPending && plural(tracks.total, "Song")}>
        <LibraryButtons />
      </ListHeader>
      <div className="mb-2">
        <OrderSelect orders={ORDERS} />
      </div>
      <Loaded of={tracks} empty={tracks.total === 0 && "There are no songs yet."}>
        <TrackList rows={rows(tracks.items)} columns={["artist", "album", "added"]} />
        <div ref={tracks.more} />
      </Loaded>
    </>
  );
};

export default SongsPage;
