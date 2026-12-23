import type { TrackResponse } from "@homebeats/contracts";
import { useQuery } from "@tanstack/react-query";
import { fetchTrack } from "@web/api/library";
import { createPlaylist } from "@web/api/playlists";
import { Dialog } from "@web/components/Dialog/Dialog";
import { AddMusic } from "@web/components/Library/AddMusic";
import { NameDialog } from "@web/components/Library/NameDialog";
import { closeDialog, useOpenDialog } from "@web/components/Shell/openDialogs";
import { ShortcutsDialog } from "@web/components/Shell/ShortcutsDialog";
import { Loaded } from "@web/components/Suspense/Loaded";
import { AddToPlaylist } from "@web/components/Tracks/AddToPlaylist";
import { EditTrack } from "@web/components/Tracks/EditTrack";
import { ShareDialog } from "@web/components/Tracks/ShareDialog";
import { TrackInfo } from "@web/components/Tracks/TrackInfo";
import { clock, fileFormat } from "@web/format";
import type { FC, ReactNode } from "react";

/** The dialog that is open from `openDialog`, if any. */
export const Dialogs: FC = () => {
  const dialog = useOpenDialog();
  if (!dialog) return null;
  switch (dialog.name) {
    case "add":
      return <AddMusic onClose={closeDialog} />;
    case "shortcuts":
      return <ShortcutsDialog onClose={closeDialog} />;
    case "newPlaylist":
      return (
        <NameDialog
          title="New Playlist"
          action="Create"
          onClose={closeDialog}
          onSave={async (name) => {
            await createPlaylist(name);
          }}
        />
      );
    case "playlist":
      return <AddToPlaylist trackIds={[dialog.trackId]} onClose={closeDialog} />;
    case "edit":
      return (
        <WithTrack id={dialog.trackId}>
          {(track) => <EditTrack track={track} onClose={closeDialog} />}
        </WithTrack>
      );
    case "info":
      return (
        <WithTrack id={dialog.trackId}>
          {(track) => <TrackInfo track={track} onClose={closeDialog} />}
        </WithTrack>
      );
    case "send":
      return (
        <WithTrack id={dialog.trackId}>
          {(track) => (
            <ShareDialog
              kind="track"
              id={track.id}
              name={track.title}
              detail={[track.artist, clock(track.durationMs / 1000), fileFormat(track)].join(" · ")}
              track={track}
              onClose={closeDialog}
            />
          )}
        </WithTrack>
      );
  }
};

type WithTrackProps = { id: string; children: (track: TrackResponse) => ReactNode };

/** The player knows less about a track than these dialogs show. */
const WithTrack: FC<WithTrackProps> = ({ id, children }) => {
  const track = useQuery({ queryKey: ["library", "track", id], queryFn: () => fetchTrack(id) });
  if (track.data) return children(track.data);
  return (
    <Dialog title="Song" onClose={closeDialog}>
      <Loaded of={track}>{null}</Loaded>
    </Dialog>
  );
};
