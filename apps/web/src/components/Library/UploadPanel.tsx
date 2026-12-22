import { useQueryClient } from "@tanstack/react-query";
import Button from "@web/components/Button/Button";
import { FileButton } from "@web/components/Form/FileButton";
import { openDialog } from "@web/components/Shell/openDialogs";
import { plural } from "@web/format";
import { needsTags } from "@web/library/tags";
import { clearUploads, type Upload, upload, useUploads } from "@web/library/uploads";
import path from "@web/routes/path";
import { type FC, useState } from "react";
import { LuUpload } from "react-icons/lu";
import { useNavigate } from "react-router-dom";

const MUSIC = ".mp3,.flac,.ogg,.oga,.opus,.m4a,.m4b,.aac,.wav,.aif,.aiff,.wv,.ape,.mpc,audio/*";

const STATUS: Record<Upload["status"], string> = {
  waiting: "Waiting",
  running: "Uploading",
  added: "Added",
  known: "Already in the Library",
  failed: "Failed",
};

/** `onLeave` runs when another screen takes over. */
export const UploadPanel: FC<{ onLeave: () => void }> = ({ onLeave }) => {
  const client = useQueryClient();
  const navigate = useNavigate();
  const uploads = useUploads();
  const [over, setOver] = useState(false);
  const add = (files: File[]) =>
    upload(files, () => void client.invalidateQueries({ queryKey: ["library"] }));
  const done = uploads.filter(({ status }) => status !== "waiting" && status !== "running").length;
  const untagged = uploads.flatMap(({ track }) =>
    track?.changeable && needsTags(track) ? [track.id] : []
  );

  const fixTags = () => {
    const [first, ...others] = untagged;
    if (first && others.length === 0) openDialog({ name: "edit", trackId: first });
    else {
      onLeave();
      navigate(path.edit("songs", untagged.join(",")));
    }
  };

  return (
    <>
      {/* biome-ignore lint/a11y/noStaticElementInteractions: the button inside does the same */}
      <div
        onDragOver={(event) => {
          event.preventDefault();
          setOver(true);
        }}
        onDragLeave={() => setOver(false)}
        onDrop={(event) => {
          event.preventDefault();
          setOver(false);
          add([...event.dataTransfer.files]);
        }}
        className={`flex flex-col items-center gap-2 rounded-lg border-2 border-dashed px-4 py-8 text-center ${over ? "border-accent bg-hover" : "border-line"}`}
      >
        <LuUpload className="text-2xl text-muted" aria-hidden />
        <p className="font-semibold">Drop Files Here</p>
        <p className="mb-2 text-xs text-muted">
          They keep their format, and their tags decide the folder.
        </p>
        <FileButton accept={MUSIC} multiple onFiles={add}>
          Choose Files
        </FileButton>
      </div>
      {uploads.length > 0 && (
        <>
          <ul className="mt-3 max-h-72 overflow-y-auto">
            {uploads.map(({ id, name, status, problem, track }) => (
              <li
                key={id}
                className="flex min-h-10 flex-wrap items-center justify-between gap-x-4 border-b border-line py-1.5"
              >
                <span className="min-w-0 truncate">{name}</span>
                {track && needsTags(track) ? (
                  <span className="text-accent-text">Needs Tags</span>
                ) : (
                  <span className={status === "added" ? "text-ok" : "text-muted"}>
                    {problem ?? STATUS[status]}
                  </span>
                )}
              </li>
            ))}
          </ul>
          <div className="mt-4 flex flex-wrap items-center justify-end gap-2">
            <p role="status" className="mr-auto text-muted">
              {done} of {uploads.length} done
            </p>
            <Button onClick={clearUploads}>Clear Done</Button>
            {untagged.length > 0 && (
              <Button variant="primary" onClick={fixTags}>
                Fix Tags for {plural(untagged.length, "File")}
              </Button>
            )}
          </div>
        </>
      )}
    </>
  );
};
