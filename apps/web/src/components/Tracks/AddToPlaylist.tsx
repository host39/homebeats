import { useQuery } from "@tanstack/react-query";
import { addToPlaylist, createPlaylist, fetchPlaylists } from "@web/api/playlists";
import Button from "@web/components/Button/Button";
import { Dialog } from "@web/components/Dialog/Dialog";
import { Field } from "@web/components/Form/Field";
import { notify } from "@web/components/Shell/Notices";
import { Loaded } from "@web/components/Suspense/Loaded";
import { plural } from "@web/format";
import { useMutate } from "@web/hooks/useMutate";
import { type FC, useState } from "react";
import { LuListMusic } from "react-icons/lu";

type AddToPlaylistProps = { trackIds: string[]; onClose: () => void };

export const AddToPlaylist: FC<AddToPlaylistProps> = ({ trackIds, onClose }) => {
  const playlists = useQuery({ queryKey: ["playlists"], queryFn: fetchPlaylists });
  const [name, setName] = useState("");
  const add = useMutate((id: string) => addToPlaylist(id, trackIds), ["playlists"]);
  const create = useMutate((text: string) => createPlaylist(text, trackIds), ["playlists"]);
  const done = (playlist: string) => () => {
    notify(`Added to ${playlist}`);
    onClose();
  };

  return (
    <Dialog title="Add to Playlist" onClose={onClose}>
      <form
        className="flex items-end gap-2"
        onSubmit={(event) => {
          event.preventDefault();
          create.mutate(name, { onSuccess: done(name) });
        }}
      >
        <div className="flex-1">
          <Field
            label="New Playlist"
            value={name}
            required
            maxLength={200}
            onChange={(event) => setName(event.currentTarget.value)}
          />
        </div>
        <Button type="submit" variant="primary" disabled={create.isPending}>
          Create
        </Button>
      </form>
      <Loaded of={playlists}>
        <ul className="mt-4">
          {playlists.data?.map((playlist) => (
            <li key={playlist.id}>
              <button
                type="button"
                className="list-row w-full text-left text-sm"
                disabled={add.isPending}
                onClick={() => add.mutate(playlist.id, { onSuccess: done(playlist.name) })}
              >
                <LuListMusic className="text-muted" aria-hidden />
                <span className="flex-1 truncate font-medium">{playlist.name}</span>
                <span className="text-xs text-muted">{plural(playlist.trackCount, "song")}</span>
              </button>
            </li>
          ))}
        </ul>
      </Loaded>
    </Dialog>
  );
};
