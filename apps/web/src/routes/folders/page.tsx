import { useQuery } from "@tanstack/react-query";
import { fetchTracks, WHOLE } from "@web/api/library";
import Button from "@web/components/Button/Button";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { Panes } from "@web/components/Layout/Panes";
import { FolderTree, useFolders } from "@web/components/Library/FolderTree";
import { ListHeader } from "@web/components/Library/ListHeader";
import { PlayButtons } from "@web/components/Library/PlayButtons";
import { Loaded } from "@web/components/Suspense/Loaded";
import { rows, TrackList } from "@web/components/Tracks/TrackList";
import { plural } from "@web/format";
import path from "@web/routes/path";
import type { FC } from "react";
import { LuFolder, LuPencil } from "react-icons/lu";
import { Link, useNavigate, useSearchParams } from "react-router-dom";

/** The music folder as it is on the disk of the server. */
const FoldersPage: FC = () => {
  const [params] = useSearchParams();
  const folder = params.get("in") ?? "";
  const list = (
    <>
      <ListHeader title="Folders" />
      <FolderTree open={folder} />
    </>
  );
  return (
    <Panes list={list}>
      <FolderView key={folder} folder={folder} />
    </Panes>
  );
};

const FolderView: FC<{ folder: string }> = ({ folder }) => {
  const navigate = useNavigate();
  const names = ["Music", ...folder.split("/").filter(Boolean)];
  const name = names.at(-1) ?? "";
  const folders = useFolders(folder);
  const tracks = useQuery({
    queryKey: ["library", "folders", folder, "tracks"],
    queryFn: () => fetchTracks({ folder, ...WHOLE }),
  });
  const songs = tracks.data?.items ?? [];
  const isEmpty = folders.data?.length === 0 && tracks.data?.items.length === 0;
  return (
    <>
      <PageTitle page={folder ? name : "Folders"} />
      <nav aria-label="Path" className="flex flex-wrap gap-x-2 text-[13px] text-muted">
        {names.slice(0, -1).map((parent, index) => {
          const place = names.slice(1, index + 1).join("/");
          return (
            <span key={place}>
              <Link className="hover:underline" to={path.folder(place)}>
                {parent}
              </Link>{" "}
              ›
            </span>
          );
        })}
      </nav>
      <ListHeader title={name}>
        {songs.length > 0 && (
          <>
            {songs.some((track) => track.changeable) && (
              <Button onClick={() => navigate(path.edit("folder", folder))}>
                <LuPencil aria-hidden />
                Edit Tags
              </Button>
            )}
            <PlayButtons tracks={songs} />
          </>
        )}
      </ListHeader>
      <Loaded of={folders} empty={isEmpty && "This folder is empty."}>
        <ul className="mb-4">
          {folders.data?.map((child) => (
            <li key={child.path}>
              <Link to={path.folder(child.path)} className="song-row">
                <LuFolder className="text-lg text-muted" aria-hidden />
                <span className="flex-1 truncate">{child.name}</span>
                <span className="text-xs text-muted">{plural(child.trackCount, "Song")}</span>
              </Link>
            </li>
          ))}
        </ul>
        {songs.length > 0 && (
          <TrackList lead="file" columns={["size", "format"]} rows={rows(songs)} />
        )}
      </Loaded>
    </>
  );
};

export default FoldersPage;
