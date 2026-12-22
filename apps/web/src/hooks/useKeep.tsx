import type { Selection } from "@homebeats/contracts";
import { chooseDownloads } from "@web/api/device";
import type { MenuItem } from "@web/components/Menu/Menu";
import { useChangeDevice, useDevice } from "@web/hooks/useDevice";
import { LuHardDriveDownload, LuHardDriveUpload } from "react-icons/lu";

/** The menu's way to keep something on this device, when the person chooses that one by one. */
export function useKeep(): (kind: keyof Selection, id: string) => MenuItem[] {
  const { data: device } = useDevice();
  const choose = useChangeDevice(chooseDownloads);
  const downloads = device?.downloads;
  if (downloads?.kind !== "selected") return () => [];
  return (kind, id) => {
    const isKept = downloads[kind].includes(id);
    const rest = downloads[kind].filter((kept) => kept !== id);
    const next = isKept ? rest : [...rest, id];
    return [
      {
        label: isKept ? "Remove From This Device" : "Keep on This Device",
        icon: isKept ? <LuHardDriveUpload /> : <LuHardDriveDownload />,
        action: () => choose.mutate({ ...downloads, [kind]: next }),
      },
    ];
  };
}
