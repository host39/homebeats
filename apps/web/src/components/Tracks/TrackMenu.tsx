import type { TrackResponse } from "@homebeats/contracts";
import { deleteTrack } from "@web/api/library";
import { Confirm } from "@web/components/Dialog/Confirm";
import { Menu, type MenuItem } from "@web/components/Menu/Menu";
import { openDialog } from "@web/components/Shell/dialogs";
import { notify } from "@web/components/Shell/Notices";
import { useMutate } from "@web/hooks/useMutate";
import { enqueue } from "@web/player/player";
import { downloadUrl, getTicket } from "@web/player/ticket";
import path from "@web/routes/path";
import { type FC, useState } from "react";
import {
  LuDisc3,
  LuDownload,
  LuInfo,
  LuListEnd,
  LuListPlus,
  LuListStart,
  LuMessageSquareText,
  LuPencil,
  LuSend,
  LuTrash2,
  LuUserRound,
} from "react-icons/lu";

async function download(trackId: string) {
  window.location.assign(downloadUrl(trackId, await getTicket()));
}

/** Everything one song can do. */
export const TrackMenu: FC<{ track: TrackResponse; before?: MenuItem[] }> = ({ track, before }) => {
  const [deleting, setDeleting] = useState(false);
  const remove = useMutate(deleteTrack, ["library", "playlists"]);
  const trackId = track.id;

  const items: MenuItem[] = [
    ...(before ?? []),
    {
      label: "Play Next",
      icon: <LuListStart />,
      action: () => {
        enqueue([track], "next");
        notify("Plays next");
      },
    },
    {
      label: "Add to Queue",
      icon: <LuListEnd />,
      action: () => {
        enqueue([track], "last");
        notify("Added to the queue");
      },
    },
    {
      label: "Add to Playlist",
      icon: <LuListPlus />,
      action: () => openDialog({ name: "playlist", trackId }),
    },
    { label: "Go to Album", icon: <LuDisc3 />, action: path.album(track.albumId) },
    { label: "Go to Artist", icon: <LuUserRound />, action: path.artist(track.artistId) },
    { label: "Send Song", icon: <LuSend />, action: () => openDialog({ name: "send", trackId }) },
    {
      label: "Download",
      icon: <LuDownload />,
      action: () => void download(trackId).catch(() => notify("The download did not start.")),
    },
    {
      label: "Song Details",
      icon: <LuInfo />,
      action: () => openDialog({ name: "info", trackId }),
    },
  ];
  if (track.changeable) {
    items.push(
      {
        label: "Edit Tags",
        icon: <LuPencil />,
        action: () => openDialog({ name: "edit", trackId }),
      },
      { label: "Edit Lyrics", icon: <LuMessageSquareText />, action: path.lyrics(trackId) },
      { label: "Delete", icon: <LuTrash2 />, action: () => setDeleting(true) }
    );
  }

  return (
    <>
      <Menu label={`Actions for ${track.title}`} items={items} />
      {deleting && (
        <Confirm
          title="Delete Song"
          action="Delete"
          onClose={() => setDeleting(false)}
          onConfirm={() => remove.mutateAsync(trackId)}
        >
          This deletes the file of “{track.title}” from the server for everyone.
        </Confirm>
      )}
    </>
  );
};
