import { PageTitle } from "@web/components/Layout/PageTitle";
import { SearchResults } from "@web/components/Library/SearchResults";
import { Loaded } from "@web/components/Suspense/Loaded";
import { useSearch } from "@web/hooks/useSearch";
import type { FC } from "react";
import { LuSearch, LuX } from "react-icons/lu";
import { useSearchParams } from "react-router-dom";

const SearchPage: FC = () => {
  // The address keeps the text for the way back.
  const [params, setParams] = useSearchParams();
  const text = params.get("q") ?? "";
  const { query, found, results, nothing } = useSearch(text);

  return (
    <>
      <PageTitle page="Search" />
      <h1 className="sr-only">Search</h1>
      <label className="mb-3 flex h-11 items-center gap-3 rounded-full border-2 border-fg px-4">
        <LuSearch className="shrink-0 text-lg" aria-hidden />
        <input
          type="search"
          aria-label="Search the library"
          placeholder="Songs, Albums, Artists, Folders, Lyrics"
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
        {text !== "" && (
          <button
            type="button"
            className="icon-button -mr-3"
            aria-label="Clear"
            onClick={() => setParams({}, { replace: true })}
          >
            <LuX />
          </button>
        )}
      </label>
      {query !== "" && (
        <Loaded of={found} empty={nothing && `Nothing matches “${query}”.`}>
          {results && <SearchResults results={results} />}
        </Loaded>
      )}
    </>
  );
};

export default SearchPage;
