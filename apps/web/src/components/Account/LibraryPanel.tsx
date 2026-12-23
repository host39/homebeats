import { hasRole } from "@rsauth/contracts";
import { useQuery } from "@tanstack/react-query";
import { fetchLibrary, startScan } from "@web/api/library";
import { useUser } from "@web/auth/session";
import { Panel } from "@web/components/Account/Panel";
import Button from "@web/components/Button/Button";
import { Setting } from "@web/components/Form/Choice";
import { Problem } from "@web/components/Form/Problem";
import { Loaded } from "@web/components/Suspense/Loaded";
import { ago, fileSize, plural } from "@web/format";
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
    <Panel title="Library Folders">
      <Loaded of={library}>
        {data && (
          <Setting
            label="Music"
            hint={
              <span role="status">
                Server Music Directory · {plural(data.trackCount, "Song")} · {fileSize(data.size)}
                {data.scan.running && " · Scanning"}
                {!data.scan.running &&
                  data.scan.finishedAt &&
                  ` · Scanned ${ago(data.scan.finishedAt)}`}
                {data.scan.unreadable > 0 &&
                  ` · ${plural(data.scan.unreadable, "File")} Cannot Be Read`}
              </span>
            }
          >
            {hasRole(user.role, "manager") && (
              <Button
                disabled={data.scan.running || scan.isPending}
                onClick={() => scan.mutate(undefined)}
              >
                Rescan
              </Button>
            )}
          </Setting>
        )}
        <Problem text={data?.scan.problem} />
      </Loaded>
    </Panel>
  );
};
