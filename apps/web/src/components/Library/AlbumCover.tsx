import { withQuery } from "@web/api/client";
import { changeArtwork, fetchReleaseArtwork, suggestReleases } from "@web/api/library";
import { Cover } from "@web/components/Artwork/Artwork";
import { ArtworkPicker, useArtworkChange } from "@web/components/Tracks/ArtworkPicker";
import { useSuggestions } from "@web/components/Tracks/Suggestions";
import { API_URL } from "@web/config";
import { useMutate } from "@web/hooks/useMutate";
import { useTicket } from "@web/player/useTicket";
import type { FC } from "react";

/** Changes the cover in all files of an album: from a file, or from a suggested release. */
export const AlbumCover: FC<{ id: string }> = ({ id }) => {
  const ticket = useTicket();
  const change = useArtworkChange((image) => changeArtwork("albums", id, image));
  const pickRelease = useMutate(async (releaseId: string) => {
    await change.mutateAsync(await fetchReleaseArtwork(releaseId));
  }, []);
  const cover = (releaseId: string) =>
    `${API_URL}${withQuery(`/api/v1/releases/${releaseId}/artwork`, { size: 96, ticket })}`;
  const { button, list } = useSuggestions({
    action: "Fetch Art",
    load: () => suggestReleases(id),
    describe: (release) => ({
      title: release.title,
      detail: [release.artist, release.year].filter(Boolean).join(", "),
      image: <Cover src={ticket && cover(release.id)} className="size-12" />,
    }),
    onPick: (release) => pickRelease.mutate(release.id),
  });
  return (
    <>
      <ArtworkPicker of="albums" id={id} change={change}>
        {button}
      </ArtworkPicker>
      {list}
    </>
  );
};
