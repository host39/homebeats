import { useQuery } from "@tanstack/react-query";
import {
  addToPlaylist,
  createPlaylist,
  fetchEntries,
  fetchPlaylists,
  removeEntry,
} from "@web/api/playlists";
import { useMutate } from "@web/hooks/useMutate";
import { useCallback } from "react";

/** Favourites are a playlist with this name, so every device and player sees them. */
export const FAVOURITES = "Favourites";

/** Whether a track is in the favourites, and a way to change that. */
export function useFavourite(trackId: string | undefined) {
  const playlists = useQuery({ queryKey: ["playlists"], queryFn: fetchPlaylists });
  const id = playlists.data?.find((playlist) => playlist.name === FAVOURITES)?.id;
  const entries = useQuery({
    queryKey: ["playlists", id, "entries"],
    queryFn: () => fetchEntries(id ?? ""),
    enabled: id !== undefined,
  });
  const places = entries.data?.filter((entry) => entry.track.id === trackId) ?? [];
  const known = playlists.data !== undefined && (id === undefined || entries.data !== undefined);

  const { mutate, isPending } = useMutate(async () => {
    if (!trackId) return;
    if (id === undefined) await createPlaylist(FAVOURITES, [trackId]);
    else if (places.length === 0) await addToPlaylist(id, [trackId]);
    else for (const place of places) await removeEntry(id, place.id);
  }, ["playlists"]);

  const ready = known && !isPending && trackId !== undefined;
  const toggle = useCallback(() => {
    if (ready) mutate(undefined);
  }, [ready, mutate]);
  return { on: places.length > 0, ready, toggle };
}
