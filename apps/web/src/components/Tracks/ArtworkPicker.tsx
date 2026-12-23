import type { EditedTracksResponse } from "@homebeats/contracts";
import type { ArtworkOf } from "@web/api/library";
import { Artwork, artworkChanged } from "@web/components/Artwork/Artwork";
import Button from "@web/components/Button/Button";
import { FileButton } from "@web/components/Form/FileButton";
import { notify } from "@web/components/Shell/Notices";
import { useMutate } from "@web/hooks/useMutate";
import type { FC, ReactNode } from "react";
import { LuImage } from "react-icons/lu";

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
  /** More buttons. */
  children?: ReactNode;
};

export const ArtworkPicker: FC<ArtworkPickerProps> = ({ of, id, change, children }) => (
  <div className="flex items-center gap-4 sm:w-38 sm:flex-col sm:items-stretch sm:gap-2">
    <Artwork of={of} id={id} size={160} className="w-28 sm:w-full" />
    <div className="flex flex-col gap-2">
      <FileButton
        accept="image/jpeg,image/png"
        disabled={change.isPending}
        onFiles={([image]) => image && change.mutate(image)}
      >
        <LuImage aria-hidden />
        Change Art
      </FileButton>
      {children}
      <Button
        className="border-transparent text-muted max-sm:hidden"
        disabled={change.isPending}
        onClick={() => change.mutate(null)}
      >
        Remove Art
      </Button>
    </div>
  </div>
);
