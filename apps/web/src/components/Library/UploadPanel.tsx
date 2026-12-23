import { useQueryClient } from "@tanstack/react-query";
import { FileButton } from "@web/components/Form/FileButton";
import { DEVICE_URL } from "@web/config";
import { filesOf, MUSIC, onlyMusic } from "@web/library/files";
import { needsTags } from "@web/library/tags";
import { type Upload, upload, useUploads } from "@web/library/uploads";
import { type FC, useState } from "react";
import { LuArrowUpToLine, LuFolder, LuMusic } from "react-icons/lu";

/** The state of a file on the right of its row. */
const Status: FC<Upload> = ({ status, sent, problem, track }) => {
  if (track && needsTags(track)) return <span className="text-accent-text">Needs Tags</span>;
  if (status === "added") return <span className="text-ok">Uploaded</span>;
  if (status === "failed") return <span className="text-danger">{problem}</span>;
  if (status === "running") return <span className="tabular-nums">{Math.round(sent * 100)}%</span>;
  return (
    <span className="text-muted">{status === "known" ? "Already in the Library" : "Waiting"}</span>
  );
};

export const UploadPanel: FC = () => {
  const client = useQueryClient();
  const uploads = useUploads();
  const [over, setOver] = useState(false);
  const add = (files: File[]) =>
    upload(files, () => void client.invalidateQueries({ queryKey: ["library"] }));

  return (
    <>
      <div className="flex flex-col gap-3 sm:hidden">
        <FileButton accept={MUSIC} multiple onFiles={add} className="min-h-14 text-sm">
          <LuMusic className="text-lg" aria-hidden />
          Pick Songs From This Phone
        </FileButton>
        {/* The apps have no chooser for folders. */}
        {!DEVICE_URL && (
          <FileButton
            accept={MUSIC}
            folder
            onFiles={(files) => add(onlyMusic(files))}
            className="min-h-14 text-sm"
          >
            <LuFolder className="text-lg" aria-hidden />
            Pick a Folder
          </FileButton>
        )}
      </div>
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
          void filesOf(event.dataTransfer).then(add);
        }}
        className={`flex items-center justify-center gap-3 rounded-lg border-2 border-dashed px-4 py-9 text-muted max-sm:hidden ${over ? "border-accent bg-hover" : "border-line"}`}
      >
        <LuArrowUpToLine className="text-xl text-fg" aria-hidden />
        Drop Audio Files or a Folder Here
        <FileButton accept={MUSIC} multiple onFiles={add}>
          Choose Files
        </FileButton>
      </div>
      <ul className="mt-2">
        {uploads.map((entry) => (
          <li
            key={entry.id}
            className="flex min-h-14 items-center justify-between gap-4 border-b border-line py-2"
          >
            <span className="min-w-0">
              <span className="block truncate">{entry.name}</span>
              {entry.track && (
                <span className="block truncate text-xs text-muted">
                  {needsTags(entry.track)
                    ? "No Tags Found"
                    : `Tags Read: ${entry.track.album}, ${entry.track.artist}`}
                </span>
              )}
            </span>
            <Status {...entry} />
          </li>
        ))}
      </ul>
    </>
  );
};
