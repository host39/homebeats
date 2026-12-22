import { hasRole } from "@rsauth/contracts";
import { useQuery } from "@tanstack/react-query";
import { fetchLibrary, startScan } from "@web/api/library";
import { useUser } from "@web/auth/session";
import { Panel } from "@web/components/Account/Panel";
import Button from "@web/components/Button/Button";
import { Loaded } from "@web/components/Suspense/Loaded";
import { fileSize, plural } from "@web/format";
import { useMutate } from "@web/hooks/useMutate";
import type { FC } from "react";

const POLL_MS = 2000;

export const LibraryPanel: FC = () => {
  const user = useUser();
  const library = useQuery({
    queryKey: ["library", "summary"],
    queryFn: fetchLibrary,
    refetchInterval: (query) => (query.state.data?.scan.running ? POLL_MS : false),
  });
  const scan = useMutate(startScan, ["library"]);
  const { data } = library;
  return (
    <Panel title="Library">
      <Loaded of={library}>
        {data && (
          <>
            <p className="text-sm">
              {plural(data.trackCount, "song")}, {plural(data.albumCount, "album")},{" "}
              {plural(data.artistCount, "artist")}, {fileSize(data.size)}
            </p>
            <p role="status" className="mt-1 text-sm text-muted">
              {data.scan.running && "Looking for changes in the music folder."}
              {!data.scan.running &&
                data.scan.finishedAt &&
                `Last checked ${new Date(data.scan.finishedAt).toLocaleString()}.`}{" "}
              {data.scan.problem}{" "}
              {data.scan.unreadable > 0 &&
                `${plural(data.scan.unreadable, "file")} cannot be read.`}
            </p>
            {hasRole(user.role, "manager") && (
              <Button
                className="mt-4"
                disabled={data.scan.running || scan.isPending}
                onClick={() => scan.mutate(undefined)}
              >
                Check the Folder Now
              </Button>
            )}
          </>
        )}
      </Loaded>
    </Panel>
  );
};
