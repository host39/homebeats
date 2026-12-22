import type { DeviceResponse, Downloads } from "@homebeats/contracts";
import { chooseDownloads, chooseFolder, syncNow } from "@web/api/device";
import { Panel } from "@web/components/Account/Panel";
import Button from "@web/components/Button/Button";
import { ServerButton } from "@web/components/Device/ServerButton";
import { Choice, Setting } from "@web/components/Form/Choice";
import { Problem } from "@web/components/Form/Problem";
import { Loaded } from "@web/components/Suspense/Loaded";
import { plural } from "@web/format";
import { useChangeDevice, useDevice } from "@web/hooks/useDevice";
import type { FC } from "react";

const KINDS = { everything: "Everything", selected: "What I Choose", nothing: "Nothing" };
const HINTS = {
  everything: "The whole library is copied to this device and plays without a connection.",
  selected: "Choose “Keep on This Device” in the menu of a song, album, artist, or playlist.",
  nothing: "Music only streams. Copies made earlier are deleted.",
};
const EMPTY = { artists: [], albums: [], playlists: [], tracks: [] };

function start(kind: Downloads["kind"]): Downloads {
  return kind === "selected" ? { kind, ...EMPTY } : { kind };
}

function progress({ wanted, ready, running, failed }: DeviceResponse["sync"]): string {
  const missing = failed > 0 ? ` ${plural(failed, "song")} could not be copied.` : "";
  if (running && ready < wanted) {
    return `Copying: ${ready.toLocaleString()} of ${plural(wanted, "song")}.${missing}`;
  }
  return `${plural(ready, "song")} on this device.${missing}`;
}

/** What a native app keeps for listening without a connection. */
export const DownloadsPanel: FC = () => {
  const query = useDevice();
  const choose = useChangeDevice(chooseDownloads);
  const folder = useChangeDevice(chooseFolder);
  const sync = useChangeDevice(syncNow);
  const device = query.data;
  return (
    <Panel title="On This Device">
      <Loaded of={query}>
        {device && (
          <>
            <Setting label="Keep on This Device" hint={HINTS[device.downloads.kind]}>
              <Choice
                label="Keep on This Device"
                options={KINDS}
                value={device.downloads.kind}
                onChange={(kind) => kind !== device.downloads.kind && choose.mutate(start(kind))}
              />
            </Setting>
            <Setting label="Folder" hint={device.folder}>
              {device.folderChangeable && (
                <Button disabled={folder.isPending} onClick={() => folder.mutate(undefined)}>
                  Change
                </Button>
              )}
            </Setting>
            <div className="setting-row">
              <p role="status">{progress(device.sync)}</p>
              <Button
                disabled={device.sync.running || !device.online}
                onClick={() => sync.mutate(undefined)}
              >
                Look for Changes
              </Button>
            </div>
            <Problem text={device.sync.problem} />
            <ServerButton className="mt-5" />
          </>
        )}
      </Loaded>
    </Panel>
  );
};
