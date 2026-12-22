import type { FolderResponse } from "@homebeats/contracts";
import { useQuery } from "@tanstack/react-query";
import { fetchFolders } from "@web/api/library";
import path from "@web/routes/path";
import { type FC, useState } from "react";
import { LuChevronDown, LuChevronRight, LuFolder } from "react-icons/lu";
import { Link } from "react-router-dom";

type NodeProps = {
  folder: Pick<FolderResponse, "name" | "path">;
  /** The folder that is on the screen. */
  open: string;
};

function isInside(folder: string, parent: string): boolean {
  return parent === "" || folder === parent || folder.startsWith(`${parent}/`);
}

export function useFolders(parent: string, enabled = true) {
  return useQuery({
    queryKey: ["library", "folders", parent],
    queryFn: () => fetchFolders(parent),
    enabled,
  });
}

/** A folder and, once it is unfolded, the folders in it. */
const Node: FC<NodeProps> = ({ folder, open }) => {
  const [toggled, setToggled] = useState<boolean>();
  const unfolded = toggled ?? isInside(open, folder.path);
  const children = useFolders(folder.path, unfolded);
  const empty = children.data?.length === 0;
  return (
    <li>
      <div
        className="list-row min-h-8 gap-1 pl-0"
        aria-current={open === folder.path ? "page" : undefined}
      >
        <button
          type="button"
          className={`flex size-7 items-center justify-center text-muted ${empty ? "invisible" : ""}`}
          aria-label={unfolded ? `Fold ${folder.name}` : `Unfold ${folder.name}`}
          aria-expanded={unfolded}
          onClick={() => setToggled(!unfolded)}
        >
          {unfolded ? <LuChevronDown /> : <LuChevronRight />}
        </button>
        <Link to={path.folder(folder.path)} className="flex min-w-0 flex-1 items-center gap-2 py-1">
          <LuFolder className="shrink-0 text-base" aria-hidden />
          <span className="truncate">{folder.name}</span>
        </Link>
      </div>
      {unfolded && !empty && (
        <ul className="ml-3.5">
          {children.data?.map((child) => (
            <Node key={child.path} folder={child} open={open} />
          ))}
        </ul>
      )}
    </li>
  );
};

export const FolderTree: FC<{ open: string }> = ({ open }) => (
  <ul>
    <Node folder={{ name: "Music", path: "" }} open={open} />
  </ul>
);
