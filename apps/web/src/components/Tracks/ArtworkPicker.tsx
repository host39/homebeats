import type { EditedTracksResponse } from "@homebeats/contracts";
import type { ArtworkOf } from "@web/api/library";
import { Artwork, artworkChanged } from "@web/components/Artwork/Artwork";
import Button from "@web/components/Button/Button";
import { FileButton } from "@web/components/Form/FileButton";
import { notify } from "@web/components/Shell/Notices";
import { useMutate } from "@web/hooks/useMutate";
import type { FC } from "react";

/** Saves a cover at once, or removes it with `null`. */
export function useArtworkChange(change: (image: Blob | null) => Promise<EditedTracksResponse>) {
  return useMutate(
    async (image: Blob | null) => {
      const { tracks, failed } = await change(image);
      artworkChanged();
      if (failed[0]) {
        throw new Error(`${tracks.length} changed, ${failed.length} not. ${failed[0].message}`);
      }
      notify(image ? "Cover saved" : "Cover removed");
    },
    ["library"]
  );
}

type ArtworkPickerProps = {
  of: ArtworkOf;
  id: string;
  change: ReturnType<typeof useArtworkChange>;
};

export const ArtworkPicker: FC<ArtworkPickerProps> = ({ of, id, change }) => (
  <div className="flex items-center gap-4 sm:w-40 sm:flex-col sm:items-stretch sm:gap-2">
    <Artwork of={of} id={id} size={160} className="w-28 sm:w-full" />
    <div className="flex flex-col gap-2">
      <FileButton
        accept="image/jpeg,image/png"
        disabled={change.isPending}
        onFiles={([image]) => image && change.mutate(image)}
      >
        Change Cover
      </FileButton>
      <Button disabled={change.isPending} onClick={() => change.mutate(null)}>
        Remove Cover
      </Button>
    </div>
  </div>
);
