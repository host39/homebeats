import type { DeviceResponse, Downloads } from "@homebeats/contracts";
import { useQuery } from "@tanstack/react-query";
import { chooseDownloads, chooseFolder, syncNow } from "@web/api/device";
import { fetchLibrary } from "@web/api/library";
import { Panel } from "@web/components/Account/Panel";
import Button from "@web/components/Button/Button";
import { ServerButton } from "@web/components/Device/ServerButton";
import { Setting } from "@web/components/Form/Choice";
import { Problem } from "@web/components/Form/Problem";
import { Loaded } from "@web/components/Suspense/Loaded";
import { fileSize, plural } from "@web/format";
import { useChangeDevice, useDevice } from "@web/hooks/useDevice";
import type { FC } from "react";

type Kind = Downloads["kind"];

const KINDS: [Kind, string][] = [
  ["everything", "Whole Library"],
  ["selected", "Only What I Pick"],
  ["nothing", "Stream Only"],
];
const EMPTY = { artists: [], albums: [], playlists: [], tracks: [] };

function start(kind: Kind): Downloads {
  return kind === "selected" ? { kind, ...EMPTY } : { kind };
}

/** What a native app keeps for listening without a connection. */
export const DownloadsPanel: FC = () => {
  const query = useDevice();
  const library = useQuery({ queryKey: ["library", "summary"], queryFn: fetchLibrary });
  const choose = useChangeDevice(chooseDownloads);
  const folder = useChangeDevice(chooseFolder);
  const sync = useChangeDevice(syncNow);
  const device = query.data;
  const hints: Record<Kind, string> = {
    everything: library.data
      ? `${plural(library.data.trackCount, "Song")} · ${fileSize(library.data.size)}`
      : "",
    selected: "Songs, Albums, Artists, Playlists and Folders Marked Keep Offline",
    nothing: "Nothing Kept on This Device",
  };
  return (
    <Panel title="Offline Downloads" about="For This Device. Each Device Has Its Own Choice.">
      <Loaded of={query}>
        {device && (
          <>
            <fieldset aria-label="What to keep on this device">
              {KINDS.map(([kind, label]) => (
                <label key={kind} className="setting-row flex-nowrap justify-start gap-3">
                  <input
                    type="radio"
                    name="downloads"
                    className="size-4.5 shrink-0 accent-accent-strong"
                    checked={device.downloads.kind === kind}
                    onChange={() => choose.mutate(start(kind))}
                  />
                  <span>
                    {label}
                    <span className="block text-xs text-muted">{hints[kind]}</span>
                  </span>
                </label>
              ))}
            </fieldset>
            <Setting
              label="Download Location"
              hint="Plain Artist and Album Folders Other Players Can Read"
            >
              {device.folderChangeable ? (
                <Button
                  className="max-w-60 min-w-0"
                  title={device.folder}
                  disabled={folder.isPending}
                  onClick={() => folder.mutate(undefined)}
                >
                  <span className="truncate">{device.folder}</span>
                </Button>
              ) : (
                <span className="text-xs wrap-anywhere text-muted">{device.folder}</span>
              )}
            </Setting>
            <Progress sync={device.sync} />
            <Problem text={device.sync.problem} />
            <div className="mt-5 flex flex-wrap gap-2">
              <Button
                disabled={device.sync.running || !device.online}
                onClick={() => sync.mutate(undefined)}
              >
                Look for Changes
              </Button>
            </div>
            <ServerButton className="mt-5" />
          </>
        )}
      </Loaded>
    </Panel>
  );
};

const Progress: FC<{ sync: DeviceResponse["sync"] }> = ({ sync: { wanted, ready, failed } }) =>
  wanted > 0 && (
    <div className="mt-4 flex items-center gap-3">
      <progress
        className="progress ok flex-1"
        value={ready}
        max={wanted}
        aria-label="Songs downloaded"
      />
      <p role="status" className="text-muted">
        {ready.toLocaleString()} of {wanted.toLocaleString()} Downloaded
        {failed > 0 && `, ${failed.toLocaleString()} Failed`}
      </p>
    </div>
  );
