import type { ShareKind, ShareResponse, TrackResponse } from "@homebeats/contracts";
import { saveFile } from "@web/api/files";
import { createShare } from "@web/api/sharing";
import { Artwork } from "@web/components/Artwork/Artwork";
import Button from "@web/components/Button/Button";
import { Dialog } from "@web/components/Dialog/Dialog";
import { ChipSelect } from "@web/components/Form/ChipSelect";
import { Setting } from "@web/components/Form/Choice";
import { CopyLink } from "@web/components/Form/CopyLink";
import { Switch } from "@web/components/Form/Switch";
import { Pills } from "@web/components/Menu/Tabs";
import { notify } from "@web/components/Shell/Notices";
import { day, fileFormat, fileName, fileSize } from "@web/format";
import { useServer } from "@web/hooks/useDevice";
import { useMutate } from "@web/hooks/useMutate";
import { downloadUrl, getTicket } from "@web/player/ticket";
import path from "@web/routes/path";
import { type FC, useState } from "react";
import { TbPlaylist } from "react-icons/tb";

type ShareDialogProps = {
  kind: ShareKind;
  id: string;
  name: string;
  /** For example the artist and the length. */
  detail: string;
  /** A single song can also be sent as a file. */
  track?: TrackResponse;
  onClose: () => void;
};

const TITLES = { track: "Send a Song", album: "Send an Album", playlist: "Send a Playlist" };
const WAYS = { link: "Share Link", file: "Send File" };
const DAYS = { 1: "1 Day", 7: "7 Days", 30: "30 Days" };

export function shareLink(server: string, share: ShareResponse): string {
  return `${server}${path.shared}#${share.token}`;
}

/** Hands the file to another app of this device, or saves it where the browser cannot do that. */
async function sendFile(track: TrackResponse): Promise<void> {
  const response = await fetch(downloadUrl(track.id, await getTicket()));
  if (!response.ok) throw new Error("The file could not be read.");
  const blob = await response.blob();
  const name = fileName(track);
  const files = [new File([blob], name, { type: blob.type })];
  if (!navigator.canShare?.({ files })) return saveFile(blob, name);
  try {
    await navigator.share({ files, title: track.title });
  } catch (error) {
    if (error instanceof DOMException && error.name === "AbortError") return;
    // A long download outlasts the click that has to start this.
    await saveFile(blob, name);
  }
}

/** A link that plays the music without an account, or the file of a song. */
export const ShareDialog: FC<ShareDialogProps> = ({ kind, id, name, detail, track, onClose }) => {
  const [way, setWay] = useState<keyof typeof WAYS>("link");
  const [days, setDays] = useState("7");
  const [downloadable, setDownloadable] = useState(false);
  const server = useServer();
  const share = useMutate(
    () => createShare({ kind, subjectId: id, days: Number(days), downloadable }),
    ["shares"]
  );
  const send = useMutate(async () => {
    if (track) await sendFile(track);
  }, []);

  const copy = async () => {
    const created = await share.mutateAsync(undefined);
    // Some browsers refuse this so long after the click. The link then shows below.
    await navigator.clipboard.writeText(shareLink(server, created));
    notify(`Link copied. It works until ${day(created.expiresAt)}.`);
    onClose();
  };
  const action =
    way === "link" ? (
      <Button
        variant="primary"
        disabled={share.isPending}
        onClick={() => void copy().catch(() => undefined)}
      >
        Copy Link
      </Button>
    ) : (
      <Button variant="primary" disabled={send.isPending} onClick={() => send.mutate(undefined)}>
        {send.isPending ? "Getting the File" : "Send File"}
      </Button>
    );

  return (
    <Dialog
      title={TITLES[kind]}
      onClose={onClose}
      phone="bare"
      action={share.data ? undefined : action}
    >
      <div className="mb-3 flex items-center gap-3">
        {kind === "playlist" ? (
          <span className="flex size-13 items-center justify-center rounded-md bg-canvas text-xl text-muted">
            <TbPlaylist aria-hidden />
          </span>
        ) : (
          <Artwork
            of={kind === "track" ? "tracks" : "albums"}
            id={id}
            size={52}
            className="size-13"
          />
        )}
        <div className="min-w-0">
          <p className="truncate font-semibold">
            <span className="sm:hidden">Send </span>
            {name}
          </p>
          <p className="truncate text-muted">{detail}</p>
        </div>
      </div>
      {track && !share.data && <Pills options={WAYS} value={way} onChange={setWay} />}
      {share.data ? (
        <>
          <CopyLink label="Link" link={shareLink(server, share.data)} />
          <p className="mt-3 text-muted">It works until {day(share.data.expiresAt)}.</p>
        </>
      ) : way === "link" ? (
        <>
          <Setting label="Link Works For">
            <ChipSelect label="Link works for" options={DAYS} value={days} onChange={setDays} />
          </Setting>
          <Switch
            label={
              <>
                Allow Download<span className="max-sm:hidden">, Not Just Listening</span>
              </>
            }
            checked={downloadable}
            onChange={setDownloadable}
          />
        </>
      ) : (
        track && (
          <Setting label="Original File">
            <span className="text-muted">
              {fileFormat(track)}, {fileSize(track.size)}
            </span>
          </Setting>
        )
      )}
    </Dialog>
  );
};
