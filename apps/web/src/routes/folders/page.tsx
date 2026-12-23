import type { FolderResponse } from "@homebeats/contracts";
import { useQuery } from "@tanstack/react-query";
import { fetchTrack, fetchTracks, WHOLE } from "@web/api/library";
import Button from "@web/components/Button/Button";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { Panes } from "@web/components/Layout/Panes";
import { FolderTree, useFolders } from "@web/components/Library/FolderTree";
import { ListHeader } from "@web/components/Library/ListHeader";
import { PlayAll } from "@web/components/Library/PlayButtons";
import { Menu } from "@web/components/Menu/Menu";
import { Loaded } from "@web/components/Suspense/Loaded";
import { rows, TrackList } from "@web/components/Tracks/TrackList";
import { plural } from "@web/format";
import { useKeeping } from "@web/hooks/useKeep";
import { useMutate } from "@web/hooks/useMutate";
import { enqueue, playTracks, usePlayer } from "@web/player/player";
import { current } from "@web/player/queue";
import path from "@web/routes/path";
import type { FC } from "react";
import { LuChevronRight, LuCircleArrowDown, LuCircleCheck, LuFolder, LuList } from "react-icons/lu";
import { MdPlayArrow } from "react-icons/md";
import { TbPlaylist } from "react-icons/tb";
import { Link, useNavigate, useSearchParams } from "react-router-dom";

/** The music folder as it is on the disk of the server. */
const FoldersPage: FC = () => {
  const [params] = useSearchParams();
  const folder = params.get("in") ?? "";
  const list = (
    <>
      <h2 className="page-heading mb-3">Folders</h2>
      <FolderTree open={folder} />
    </>
  );
  return (
    <Panes list={list}>
      <FolderView key={folder} folder={folder} />
    </Panes>
  );
};

const Breadcrumb: FC<{ names: string[] }> = ({ names }) => (
  <nav aria-label="Path" className="mb-2 xl:mb-1">
    <ol className="flex flex-wrap items-center gap-x-1.5 text-[13px] text-muted">
      {names.map((name, index) => {
        const place = names.slice(1, index + 1).join("/");
        return index === names.length - 1 ? (
          <li key={place} aria-current="page" className="font-semibold text-fg">
            {name}
          </li>
        ) : (
          <li key={place} className="flex items-center gap-1.5">
            <Link className="hover:underline max-xl:py-2" to={path.folder(place)}>
              {name}
            </Link>
            <LuChevronRight aria-hidden />
          </li>
        );
      })}
    </ol>
  </nav>
);

const FolderView: FC<{ folder: string }> = ({ folder }) => {
  const { offered, isKept, keep } = useKeeping();
  const names = ["Music", ...folder.split("/").filter(Boolean)];
  const name = names.at(-1) ?? "";
  const folders = useFolders(folder);
  const tracks = useQuery({
    queryKey: ["library", "folders", folder, "tracks"],
    queryFn: () => fetchTracks({ folder, ...WHOLE }),
  });
  const songs = tracks.data?.items ?? [];
  const ids = songs.map((track) => track.id);
  const on = isKept("tracks", ids);
  const isEmpty = folders.data?.length === 0 && tracks.data?.items.length === 0;
  return (
    <>
      <PageTitle page={folder ? name : "Folders"} />
      <Breadcrumb names={names} />
      <ListHeader title={name} top>
        {songs.length > 0 && (
          <>
            {offered && (
              <Button aria-pressed={on} onClick={() => keep("tracks", ids, !on)}>
                {on ? <LuCircleCheck aria-hidden /> : <LuCircleArrowDown aria-hidden />}
                {on ? "Kept Offline" : "Keep Offline"}
              </Button>
            )}
            <PlayAll tracks={songs} label="Play Folder" />
          </>
        )}
      </ListHeader>
      <Loaded of={folders} empty={isEmpty && "This folder is empty."}>
        <ul>
          {folders.data?.map((child) => (
            <FolderRow key={child.path} folder={child} />
          ))}
        </ul>
        {songs.length > 0 && (
          <TrackList lead="file" columns={["size", "format"]} rows={rows(songs)} />
        )}
        <p className="mt-3 text-xs text-muted">
          Same Folders as the Server, So Nothing Hides Behind Tags
        </p>
      </Loaded>
    </>
  );
};

const FolderRow: FC<{ folder: FolderResponse }> = ({
  folder: { path: place, name, trackCount },
}) => {
  const navigate = useNavigate();
  const playingId = usePlayer((state) => current(state.queue)?.track.id);
  const playing = useQuery({
    queryKey: ["library", "track", playingId],
    queryFn: () => fetchTrack(playingId ?? ""),
    enabled: playingId !== undefined,
  });
  const isPlaying = playing.data?.path.startsWith(`${place}/`) ?? false;
  const load = useMutate(async (use: "play" | "queue") => {
    const { items } = await fetchTracks({ folder: place, ...WHOLE });
    if (items.length === 0) throw new Error("The songs are in the folders inside.");
    if (use === "play") playTracks(items);
    else enqueue(items, "last");
  }, []);
  return (
    <li className={`song-row ${isPlaying ? "bg-selected" : ""}`}>
      <Link to={path.folder(place)} className="flex min-w-0 flex-1 items-center gap-3 self-stretch">
        <LuFolder className="shrink-0 text-lg text-muted max-lg:mx-1" aria-hidden />
        <span className="flex min-w-0 flex-1 items-center gap-3 max-lg:flex-col max-lg:items-start max-lg:justify-center max-lg:gap-0">
          <span className="max-w-full flex-1 truncate max-lg:flex-none max-lg:font-semibold">
            {name}
          </span>
          <span className="text-xs text-muted">
            {plural(trackCount, "Song")}
            {isPlaying && " · Playing"}
          </span>
        </span>
      </Link>
      <div className="row-menu -mr-2">
        <Menu
          label={`Actions for ${name}`}
          items={[
            { label: "Play Folder", icon: <MdPlayArrow />, action: () => load.mutate("play") },
            { label: "Add to Queue", icon: <TbPlaylist />, action: () => load.mutate("queue") },
            {
              label: "Edit Many",
              icon: <LuList />,
              action: () => navigate(path.edit("folder", place)),
            },
          ]}
        />
      </div>
    </li>
  );
};

export default FoldersPage;
