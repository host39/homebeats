import { useQuery } from "@tanstack/react-query";
import { fetchLibrary } from "@web/api/library";
import Button from "@web/components/Button/Button";
import { Dialog } from "@web/components/Dialog/Dialog";
import { IMPORT_FORM, ImportPanel } from "@web/components/Library/ImportPanel";
import { UploadPanel } from "@web/components/Library/UploadPanel";
import { Tabs } from "@web/components/Menu/Tabs";
import { openDialog } from "@web/components/Shell/openDialogs";
import { plural } from "@web/format";
import { needsTags } from "@web/library/tags";
import { clearUploads, useUploads } from "@web/library/uploads";
import path from "@web/routes/path";
import { type FC, useState } from "react";
import { LuArrowUpToLine, LuLink } from "react-icons/lu";
import { useNavigate } from "react-router-dom";

const TABS = {
  upload: { label: "Upload Files", icon: <LuArrowUpToLine aria-hidden /> },
  import: { label: "Import From a Link", icon: <LuLink aria-hidden /> },
};

/** Files from this device, or from websites on servers that are set up for it. */
export const AddMusic: FC<{ onClose: () => void }> = ({ onClose }) => {
  const navigate = useNavigate();
  const [tab, setTab] = useState<keyof typeof TABS>("upload");
  const library = useQuery({ queryKey: ["library", "summary"], queryFn: fetchLibrary });
  const untagged = useUploads().flatMap(({ track }) =>
    track?.changeable && needsTags(track) ? [track.id] : []
  );

  const close = () => {
    clearUploads();
    onClose();
  };
  const fixTags = () => {
    const [first, ...others] = untagged;
    close();
    if (first && others.length === 0) openDialog({ name: "edit", trackId: first });
    else navigate(path.edit("songs", untagged.join(",")));
  };
  const fix = untagged.length > 0 && (
    <Button variant="primary" onClick={fixTags}>
      Fix Tags for {plural(untagged.length, "File")}
    </Button>
  );

  return (
    <Dialog
      title="Add Music"
      onClose={close}
      width="medium"
      phone="full"
      leave="Close"
      // Never empty, for the button beside it.
      action={
        tab === "upload" ? (
          fix || <span />
        ) : (
          <Button type="submit" form={IMPORT_FORM} variant="primary">
            Import
          </Button>
        )
      }
    >
      {library.data?.importsAvailable && <Tabs tabs={TABS} value={tab} onChange={setTab} />}
      {tab === "upload" ? <UploadPanel /> : <ImportPanel />}
    </Dialog>
  );
};
