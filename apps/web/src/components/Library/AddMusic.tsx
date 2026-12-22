import { useQuery } from "@tanstack/react-query";
import { fetchLibrary } from "@web/api/library";
import { Dialog } from "@web/components/Dialog/Dialog";
import { ImportPanel } from "@web/components/Library/ImportPanel";
import { UploadPanel } from "@web/components/Library/UploadPanel";
import { Tabs } from "@web/components/Menu/Tabs";
import { type FC, useState } from "react";

const TABS = { upload: "Upload Files", import: "Import From a Link" };

/** Files from this device, or from websites on servers that are set up for it. */
export const AddMusic: FC<{ onClose: () => void }> = ({ onClose }) => {
  const [tab, setTab] = useState<keyof typeof TABS>("upload");
  const library = useQuery({ queryKey: ["library", "summary"], queryFn: fetchLibrary });
  return (
    <Dialog title="Add Music" onClose={onClose} wide>
      {library.data?.importsAvailable && <Tabs tabs={TABS} value={tab} onChange={setTab} />}
      {tab === "upload" ? <UploadPanel onLeave={onClose} /> : <ImportPanel />}
    </Dialog>
  );
};
