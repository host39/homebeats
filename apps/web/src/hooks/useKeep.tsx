import type { Selection } from "@homebeats/contracts";
import { useQuery } from "@tanstack/react-query";
import { chooseDownloads, fetchKeptTracks } from "@web/api/device";
import type { MenuItem } from "@web/components/Menu/Menu";
import { DEVICE_URL } from "@web/config";
import { useChangeDevice, useDevice } from "@web/hooks/useDevice";
import { LuCircleArrowDown, LuCircleX } from "react-icons/lu";

const NOTHING: Selection = { artists: [], albums: [], playlists: [], tracks: [] };

/** Keeps something on this device, when the person does not keep everything anyway. */
export function useKeeping() {
  const { data: device } = useDevice();
  const choose = useChangeDevice(chooseDownloads);
  const downloads = device?.downloads;
  const selection = downloads?.kind === "selected" ? downloads : NOTHING;
  return {
    /** Whether there is something to choose. */
    offered: downloads !== undefined && downloads.kind !== "everything",
    isKept: (kind: keyof Selection, ids: string[]) =>
      downloads?.kind === "everything" ||
      (ids.length > 0 && ids.every((id) => selection[kind].includes(id))),
    keep: (kind: keyof Selection, ids: string[], on: boolean) => {
      const rest = selection[kind].filter((id) => !ids.includes(id));
      const next = on ? [...rest, ...ids] : rest;
      choose.mutate({ ...selection, kind: "selected", [kind]: next });
    },
  };
}

/** The menu's way to keep one thing. */
export function useKeep(): (kind: keyof Selection, id: string) => MenuItem[] {
  const { offered, isKept, keep } = useKeeping();
  return (kind, id) => {
    if (!offered) return [];
    const on = isKept(kind, [id]);
    return [
      {
        label: on ? "Remove From This Device" : "Keep on This Device",
        icon: on ? <LuCircleX /> : <LuCircleArrowDown />,
        action: () => keep(kind, [id], !on),
      },
    ];
  };
}

/** The tracks that are on this device already. Empty in a browser. */
export function useKeptTracks(): ReadonlySet<string> {
  const { data: device } = useDevice();
  const kept = useQuery({
    // Asks again when a download ended.
    queryKey: ["device", "tracks", device?.sync],
    queryFn: fetchKeptTracks,
    enabled: DEVICE_URL !== undefined && device !== undefined,
    placeholderData: (before) => before,
    select: (ids) => new Set(ids),
  });
  return kept.data ?? NONE;
}

const NONE: ReadonlySet<string> = new Set();
