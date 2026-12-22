import { useMutation, useQueryClient } from "@tanstack/react-query";

/** The first part of every query key, so a change can refresh what it touches. */
export type Topic =
  | "library"
  | "playlists"
  | "shares"
  | "imports"
  | "players"
  | "people"
  | "lyrics"
  | "sessions"
  | "tokens";

/** A change on the server. When it is done, everything shown about `topics` loads again. */
export function useMutate<Input, Output>(
  change: (input: Input) => Promise<Output>,
  topics: Topic[]
) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: change,
    onSettled: () =>
      Promise.all(topics.map((topic) => client.invalidateQueries({ queryKey: [topic] }))),
  });
}
