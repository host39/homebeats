import Button from "@web/components/Button/Button";
import { Dialog } from "@web/components/Dialog/Dialog";
import { Choice } from "@web/components/Form/Choice";
import { Problem } from "@web/components/Form/Problem";
import { getHistory, useHistoryState } from "@web/history/useHistory";
import { useAsync } from "@web/hooks/useAsync";
import { type FC, useState } from "react";

const HOUR_MS = 3_600_000;
const PERIODS = { hour: "Last Hour", day: "Last 24 Hours", week: "Last 7 Days", all: "Everything" };
const LENGTHS = { hour: HOUR_MS, day: 24 * HOUR_MS, week: 7 * 24 * HOUR_MS };

/** Deletes a period, or everything. A locked history can only go as a whole. */
export const DeleteHistory: FC<{ onClose: () => void }> = ({ onClose }) => {
  const { status } = useHistoryState();
  const { busy, problem, run } = useAsync();
  const isOpen = status === "off" || status === "unlocked";
  const [period, setPeriod] = useState<keyof typeof PERIODS>(isOpen ? "hour" : "all");
  const remove = async () => {
    const history = getHistory();
    if (period === "all") await history.removeAll();
    else {
      const start = Date.now() - LENGTHS[period];
      await history.remove(({ at }) => at >= start);
    }
    onClose();
  };
  return (
    <Dialog title="Delete History" onClose={onClose}>
      {isOpen && <Choice label="Period" options={PERIODS} value={period} onChange={setPeriod} />}
      <p className="mt-3 text-sm text-muted">
        {status === "off"
          ? "This cannot be undone."
          : "It is deleted on the server and on all your devices. This cannot be undone."}
      </p>
      <Problem text={problem} />
      <div className="mt-5 flex justify-end gap-3">
        <Button onClick={onClose}>Cancel</Button>
        <Button variant="danger" disabled={busy} onClick={() => void run(remove)}>
          Delete
        </Button>
      </div>
    </Dialog>
  );
};
