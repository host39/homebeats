import { saveOnDevice, saveTrackOnDevice } from "@web/api/device";
import { notify } from "@web/components/Shell/Notices";
import { DEVICE_URL } from "@web/config";
import { downloadUrl, getTicket } from "@web/player/ticket";

/** Saves a file for other programs. */
export async function saveFile(blob: Blob, name: string): Promise<void> {
  if (DEVICE_URL !== undefined) {
    notify(`Saved as ${await saveOnDevice(name, blob)}`);
    return;
  }
  const link = document.createElement("a");
  link.href = URL.createObjectURL(blob);
  link.download = name;
  link.click();
  // The browser reads the address after this function has returned.
  setTimeout(() => URL.revokeObjectURL(link.href), 60_000);
}

/** Saves the original file of a song. */
export async function saveTrack(id: string): Promise<void> {
  if (DEVICE_URL !== undefined) notify(`Saved as ${await saveTrackOnDevice(id)}`);
  else window.location.assign(downloadUrl(id, await getTicket()));
}
