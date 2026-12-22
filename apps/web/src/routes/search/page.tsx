import { PageTitle } from "@web/components/Layout/PageTitle";
import { AlbumGrid } from "@web/components/Library/AlbumGrid";
import { ArtistList } from "@web/components/Library/ArtistList";
import { Loaded } from "@web/components/Suspense/Loaded";
import { rows, TrackList } from "@web/components/Tracks/TrackList";
import { useSearch } from "@web/hooks/useSearch";
import type { FC } from "react";
import { LuSearch } from "react-icons/lu";
import { useSearchParams } from "react-router-dom";

const SearchPage: FC = () => {
  // The address keeps the text for the way back.
  const [params, setParams] = useSearchParams();
  const text = params.get("q") ?? "";
  const { query, found, artists, albums, tracks, nothing } = useSearch(text);

  return (
    <>
      <PageTitle page="Search" />
      <h1 className="sr-only">Search</h1>
      <label className="mb-5 flex h-11 items-center gap-3 rounded-full border-2 border-fg px-4">
        <LuSearch className="shrink-0 text-lg" aria-hidden />
        <input
          type="search"
          aria-label="Search the library"
          placeholder="Songs, Albums, Artists"
          className="min-w-0 flex-1 bg-transparent text-base focus:outline-none"
          value={text}
          // The page has nothing else to do.
          // biome-ignore lint/a11y/noAutofocus: people come here to type
          autoFocus
          onChange={(event) => {
            const { value } = event.currentTarget;
            setParams(value ? { q: value } : {}, { replace: true });
          }}
        />
      </label>
      {query !== "" && (
        <Loaded of={found} empty={nothing && `Nothing matches “${query}”.`}>
          <div className="flex flex-col gap-6">
            {tracks.length > 0 && (
              <section>
                <h2 className="section-heading mb-1">Songs</h2>
                <TrackList rows={rows(tracks)} columns={["artist", "album"]} />
              </section>
            )}
            {albums.length > 0 && (
              <section>
                <h2 className="section-heading mb-3">Albums</h2>
                <AlbumGrid albums={albums} />
              </section>
            )}
            {artists.length > 0 && (
              <section>
                <h2 className="section-heading mb-1">Artists</h2>
                <ArtistList artists={artists} />
              </section>
            )}
          </div>
        </Loaded>
      )}
    </>
  );
};

export default SearchPage;
