import { fetchTracks, WHOLE } from "@web/api/library";
import Button from "@web/components/Button/Button";
import { openDialog } from "@web/components/Shell/openDialogs";
import { useMutate } from "@web/hooks/useMutate";
import { playTracks } from "@web/player/player";
import type { FC } from "react";
import { LuPlus, LuShuffle } from "react-icons/lu";

/** What the lists of the whole library offer. */
export const LibraryButtons: FC = () => {
  // The server picks the songs, so a large library does not have to load first.
  const shuffle = useMutate(() => fetchTracks({ order: "random", ...WHOLE }), []);
  return (
    <>
      <Button onClick={() => openDialog({ name: "add" })}>
        <LuPlus aria-hidden />
        Add Music
      </Button>
      <Button
        variant="primary"
        disabled={shuffle.isPending}
        onClick={() =>
          shuffle.mutate(undefined, { onSuccess: ({ items }) => items[0] && playTracks(items) })
        }
      >
        <LuShuffle aria-hidden />
        Shuffle All
      </Button>
    </>
  );
};
