import type { ImportItemStatus, ImportResponse, ImportStatus } from "@homebeats/contracts";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { cancelImport, fetchImports, startImport } from "@web/api/sharing";
import Button from "@web/components/Button/Button";
import { Field } from "@web/components/Form/Field";
import { Switch } from "@web/components/Form/Switch";
import { useMutate } from "@web/hooks/useMutate";
import { type FC, useEffect, useState } from "react";

const POLL_MS = 2000;

const STATUS: Record<ImportStatus, string> = {
  waiting: "Waiting",
  running: "Importing",
  done: "Done",
  failed: "Failed",
  canceled: "Canceled",
};
const ITEM_STATUS: Record<ImportItemStatus, string> = {
  added: "Added",
  known: "Already in the Library",
  failed: "Failed",
};

const isOpen = ({ status }: ImportResponse) => status === "waiting" || status === "running";

/** Fetches music from websites, on servers that are set up for it. */
export const ImportPanel: FC = () => {
  const client = useQueryClient();
  const [address, setAddress] = useState("");
  const [wholeList, setWholeList] = useState(false);
  const imports = useQuery({
    queryKey: ["imports"],
    queryFn: fetchImports,
    refetchInterval: (query) => (query.state.data?.some(isOpen) ? POLL_MS : false),
  });
  const start = useMutate(() => startImport(address, wholeList), ["imports"]);
  const cancel = useMutate(cancelImport, ["imports"]);

  // New tracks show in the library as they arrive.
  const handled = imports.data?.reduce((sum, job) => sum + job.items.length, 0) ?? 0;
  useEffect(() => {
    if (handled > 0) void client.invalidateQueries({ queryKey: ["library"] });
  }, [client, handled]);

  return (
    <>
      <form
        className="flex flex-col gap-3"
        onSubmit={(event) => {
          event.preventDefault();
          start.mutate(undefined, { onSuccess: () => setAddress("") });
        }}
      >
        <Field
          label="Link"
          type="url"
          required
          placeholder="https://"
          value={address}
          onChange={(event) => setAddress(event.currentTarget.value)}
        />
        <Switch label="The Whole Album or Playlist" checked={wholeList} onChange={setWholeList} />
        <div className="flex items-center justify-between gap-4">
          <p className="text-xs text-muted">Import only music you may copy.</p>
          <Button type="submit" variant="primary" disabled={start.isPending}>
            Import
          </Button>
        </div>
      </form>
      <ul className="mt-4 flex flex-col gap-4">
        {imports.data?.map((job) => (
          <li key={job.id} className="border-t border-line pt-4 text-sm">
            <div className="flex items-center gap-4">
              <span className="min-w-0 flex-1 truncate font-medium">{job.address}</span>
              <span className="text-muted">{STATUS[job.status]}</span>
              {isOpen(job) && <Button onClick={() => cancel.mutate(job.id)}>Cancel</Button>}
            </div>
            {job.problem && <p className="mt-1 text-danger">{job.problem}</p>}
            <ul className="mt-1 max-h-60 overflow-y-auto">
              {job.items.map((item, place) => (
                // Items are only ever added at the end.
                // biome-ignore lint/suspicious/noArrayIndexKey: failed items have no ids
                <li key={place} className="flex flex-wrap justify-between gap-x-4 py-1 text-muted">
                  <span className="min-w-0 truncate">{item.title ?? "A song"}</span>
                  <span>{item.problem ?? ITEM_STATUS[item.status]}</span>
                </li>
              ))}
            </ul>
          </li>
        ))}
      </ul>
    </>
  );
};
