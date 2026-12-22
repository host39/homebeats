import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { search } from "@web/api/library";
import { useEffect, useState } from "react";

/** Typing pauses this long before the server is asked. */
const PAUSE_MS = 200;

/** What the library has for the text. `query` is the text the answer belongs to. */
export function useSearch(text: string) {
  const [query, setQuery] = useState(text.trim());
  useEffect(() => {
    const timer = setTimeout(() => setQuery(text.trim()), PAUSE_MS);
    return () => clearTimeout(timer);
  }, [text]);

  const found = useQuery({
    queryKey: ["library", "search", query],
    queryFn: ({ signal }) => search(query, signal),
    enabled: query !== "",
    placeholderData: keepPreviousData,
  });
  const { artists = [], albums = [], tracks = [] } = (query && found.data) || {};
  const nothing = found.data !== undefined && artists.length + albums.length + tracks.length === 0;
  return { query, found, artists, albums, tracks, nothing };
}
