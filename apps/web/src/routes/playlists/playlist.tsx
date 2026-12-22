import { useQuery } from "@tanstack/react-query";
import { saveFile } from "@web/api/files";
import {
  deletePlaylist,
  exportPlaylist,
  fetchEntries,
  fetchPlaylist,
  moveEntry,
  removeEntry,
  renamePlaylist,
} from "@web/api/playlists";
import { Confirm } from "@web/components/Dialog/Confirm";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { BackButton, ListHeader } from "@web/components/Library/ListHeader";
import { NameDialog } from "@web/components/Library/NameDialog";
import { PlayButtons } from "@web/components/Library/PlayButtons";
import { Menu, type MenuItem } from "@web/components/Menu/Menu";
import { Loaded } from "@web/components/Suspense/Loaded";
import { ShareDialog } from "@web/components/Tracks/ShareDialog";
import { TrackList } from "@web/components/Tracks/TrackList";
import { length, plural } from "@web/format";
import { useKeep } from "@web/hooks/useKeep";
import { useMutate } from "@web/hooks/useMutate";
import path from "@web/routes/path";
import { type FC, useState } from "react";
import {
  LuArrowDown,
  LuArrowUp,
  LuDownload,
  LuPencil,
  LuShare2,
  LuTrash2,
  LuType,
  LuX,
} from "react-icons/lu";
import { useNavigate } from "react-router-dom";

export const PlaylistView: FC<{ id: string }> = ({ id }) => {
  const navigate = useNavigate();
  const keep = useKeep();
  const [open, setOpen] = useState<"rename" | "share" | "delete" | null>(null);
  const query = useQuery({ queryKey: ["playlists", id], queryFn: () => fetchPlaylist(id) });
  const list = useQuery({
    queryKey: ["playlists", id, "entries"],
    queryFn: () => fetchEntries(id),
  });
  const entries = list.data ?? [];
  const playlist = query.data;

  const remove = useMutate((entryId: string) => removeEntry(id, entryId), ["playlists"]);
  const move = useMutate(
    ({ from, to }: { from: number; to: number }) => {
      const entry = entries[from];
      if (!entry) return Promise.resolve();
      // The place counts without the entry itself.
      const before = entries[to < from ? to : to + 1];
      return moveEntry(id, entry.id, before?.id ?? null);
    },
    ["playlists"]
  );
  const save = useMutate(async () => {
    await saveFile(await exportPlaylist(id), `${playlist?.name ?? "playlist"}.m3u8`);
  }, []);

  const rowMenu = (index: number): MenuItem[] => {
    const items: MenuItem[] = [];
    const to = (place: number) => () => move.mutate({ from: index, to: place });
    if (index > 0) items.push({ label: "Move Up", icon: <LuArrowUp />, action: to(index - 1) });
    if (index < entries.length - 1) {
      items.push({ label: "Move Down", icon: <LuArrowDown />, action: to(index + 1) });
    }
    const entry = entries[index];
    if (entry) {
      items.push({
        label: "Remove from Playlist",
        icon: <LuX />,
        action: () => remove.mutate(entry.id),
      });
    }
    return items;
  };

  return (
    <Loaded of={query}>
      {playlist && (
        <>
          <PageTitle page={playlist.name} />
          <BackButton to={path.playlists} className="xl:hidden" />
          <ListHeader
            title={playlist.name}
            detail={`${plural(playlist.trackCount, "Song")} · ${length(playlist.durationMs)}`}
          >
            <PlayButtons tracks={entries.map((entry) => entry.track)} />
            <Menu
              label={`Actions for ${playlist.name}`}
              items={[
                { label: "Edit Tags", icon: <LuPencil />, action: path.edit("playlist", id) },
                { label: "Rename", icon: <LuType />, action: () => setOpen("rename") },
                { label: "Share", icon: <LuShare2 />, action: () => setOpen("share") },
                {
                  label: "Export M3U",
                  icon: <LuDownload />,
                  action: () => save.mutate(undefined),
                },
                ...keep("playlists", id),
                { label: "Delete", icon: <LuTrash2 />, action: () => setOpen("delete") },
              ]}
            />
          </ListHeader>
          <Loaded
            of={list}
            empty={
              list.data?.length === 0 &&
              "This playlist is empty. Add music from the menu beside a song."
            }
          >
            <TrackList
              columns={["artist", "album"]}
              rows={entries.map((entry) => ({ key: entry.id, track: entry.track }))}
              menu={rowMenu}
              onMove={(from, to) => move.mutate({ from, to })}
            />
          </Loaded>
          {open === "rename" && (
            <NameDialog
              title="Rename Playlist"
              action="Rename"
              name={playlist.name}
              onSave={(name) => renamePlaylist(id, name)}
              onClose={() => setOpen(null)}
            />
          )}
          {open === "share" && (
            <ShareDialog
              kind="playlist"
              id={id}
              name={playlist.name}
              onClose={() => setOpen(null)}
            />
          )}
          {open === "delete" && (
            <Confirm
              title="Delete Playlist"
              action="Delete"
              onClose={() => setOpen(null)}
              onConfirm={async () => {
                await deletePlaylist(id);
                navigate(path.playlists, { replace: true });
              }}
            >
              “{playlist.name}” goes away on all devices. The music stays in the library.
            </Confirm>
          )}
        </>
      )}
    </Loaded>
  );
};
