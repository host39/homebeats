import type { ShareKind, ShareResponse, TrackResponse } from "@homebeats/contracts";
import { saveFile } from "@web/api/files";
import { createShare } from "@web/api/sharing";
import Button from "@web/components/Button/Button";
import { Dialog } from "@web/components/Dialog/Dialog";
import { Choice } from "@web/components/Form/Choice";
import { CopyLink } from "@web/components/Form/CopyLink";
import { Switch } from "@web/components/Form/Switch";
import { Tabs } from "@web/components/Menu/Tabs";
import { day, fileFormat, fileName, fileSize } from "@web/format";
import { useServer } from "@web/hooks/useDevice";
import { useMutate } from "@web/hooks/useMutate";
import { downloadUrl, getTicket } from "@web/player/ticket";
import path from "@web/routes/path";
import { type FC, useState } from "react";
import { LuSend } from "react-icons/lu";

type ShareDialogProps = {
  kind: ShareKind;
  id: string;
  name: string;
  /** A single song can also be sent as a file. */
  track?: TrackResponse;
  onClose: () => void;
};

const TABS = { link: "Share Link", file: "Send File" };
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

export const ShareDialog: FC<ShareDialogProps> = ({ kind, id, name, track, onClose }) => {
  const [tab, setTab] = useState<keyof typeof TABS>("link");
  return (
    <Dialog title={`Send ${name}`} onClose={onClose}>
      {track && <Tabs tabs={TABS} value={tab} onChange={setTab} />}
      {track && tab === "file" ? <SendFile track={track} /> : <ShareLink kind={kind} id={id} />}
    </Dialog>
  );
};

/** A link that plays the music without an account. */
const ShareLink: FC<{ kind: ShareKind; id: string }> = ({ kind, id }) => {
  const [days, setDays] = useState<`${keyof typeof DAYS}`>("7");
  const [downloadable, setDownloadable] = useState(false);
  const server = useServer();
  const share = useMutate(
    () => createShare({ kind, subjectId: id, days: Number(days), downloadable }),
    ["shares"]
  );
  if (share.data) {
    return (
      <>
        <CopyLink label="Link" link={shareLink(server, share.data)} />
        <p className="mt-3 text-muted">
          It works until {day(share.data.expiresAt)}. You can end it earlier in Settings.
        </p>
      </>
    );
  }
  return (
    <>
      <p className="text-muted">
        Anyone with the link can play this without an account. Share only what you may share.
      </p>
      <p className="field-label mt-4 mb-1.5">The Link Works For</p>
      <Choice label="The link works for" options={DAYS} value={days} onChange={setDays} />
      <Switch label="Allow Download" checked={downloadable} onChange={setDownloadable} />
      <div className="mt-5 flex justify-end">
        <Button
          variant="primary"
          disabled={share.isPending}
          onClick={() => share.mutate(undefined)}
        >
          Create Link
        </Button>
      </div>
    </>
  );
};

const SendFile: FC<{ track: TrackResponse }> = ({ track }) => {
  const send = useMutate(() => sendFile(track), []);
  return (
    <>
      <p className="text-muted">
        The original file, {fileFormat(track)}, {fileSize(track.size)}. Send only what you may
        share.
      </p>
      <div className="mt-5 flex justify-end">
        <Button variant="primary" disabled={send.isPending} onClick={() => send.mutate(undefined)}>
          <LuSend aria-hidden />
          {send.isPending ? "Getting the File" : "Send File"}
        </Button>
      </div>
    </>
  );
};
