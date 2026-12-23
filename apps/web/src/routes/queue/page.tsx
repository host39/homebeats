import { createPlaylist } from "@web/api/playlists";
import { Artwork } from "@web/components/Artwork/Artwork";
import Button from "@web/components/Button/Button";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { ListHeader } from "@web/components/Library/ListHeader";
import { NameDialog } from "@web/components/Library/NameDialog";
import { Menu, type MenuItem } from "@web/components/Menu/Menu";
import { notify } from "@web/components/Shell/Notices";
import { Grip } from "@web/components/Tracks/TrackList";
import { clock, length, plural } from "@web/format";
import { useReorder } from "@web/hooks/useReorder";
import {
  addQueue,
  clearQueue,
  closeQueue,
  moveQueueItem,
  playQueueItem,
  removeQueueItem,
  switchQueue,
  usePlayer,
} from "@web/player/player";
import type { Queue, QueueItem } from "@web/player/queue";
import path from "@web/routes/path";
import { type FC, useState } from "react";
import { LuArrowDown, LuArrowUp, LuDisc3, LuListX, LuPlus, LuUserRound, LuX } from "react-icons/lu";
import { TbPlaylistAdd } from "react-icons/tb";

function left({ items, index }: Queue, position: number): string {
  const rest = items.slice(Math.max(index, 0));
  const milliseconds = rest.reduce((sum, { track }) => sum + track.durationMs, 0);
  return `${length(Math.max(milliseconds - position * 1000, 0))} Left`;
}

/** What plays now and next. A second queue waits where it was left. */
const QueuePage: FC = () => {
  const queue = usePlayer((state) => state.queue);
  const queues = usePlayer((state) => state.queues);
  const openQueue = usePlayer((state) => state.openQueue);
  // A new minute is soon enough.
  const minutes = usePlayer((state) => Math.floor(state.position / 60));
  const [naming, setNaming] = useState(false);
  const empty = queue.items.length === 0;
  const trackIds = queue.items.map(({ track }) => track.id);

  const about = !empty && `${plural(queue.items.length, "Song")} · ${left(queue, minutes * 60)}`;
  const more: MenuItem[] = [
    { label: "New Queue", icon: <LuPlus />, action: addQueue },
    { label: "Clear Queue", icon: <LuListX />, action: clearQueue },
  ];
  if (queues.length > 1) more.push({ label: "Close Queue", icon: <LuX />, action: closeQueue });

  return (
    <>
      <PageTitle page="Queue" />
      <ListHeader title="Queue" detail={about} top>
        <Button disabled={empty} onClick={() => setNaming(true)}>
          <TbPlaylistAdd aria-hidden />
          Save as Playlist
        </Button>
        <Button disabled={empty} onClick={clearQueue}>
          <LuX aria-hidden />
          Clear
        </Button>
      </ListHeader>
      <div className="mb-3 flex flex-wrap items-center gap-2 max-xl:mb-1">
        {queues.map((entry, index) => {
          const isOpen = entry.id === openQueue;
          const album = (isOpen ? queue : entry.queue).items[0]?.track.album;
          return (
            <button
              key={entry.id}
              type="button"
              className="chip"
              aria-pressed={isOpen}
              onClick={() => switchQueue(entry.id)}
            >
              Queue {index + 1}
              {album && (
                <span className="-ml-1.5 hidden max-w-40 truncate xl:block">, {album}</span>
              )}
            </button>
          );
        })}
        <button type="button" className="chip max-xl:hidden" onClick={addQueue}>
          <LuPlus aria-hidden />
          New Queue
        </button>
        {queues.length > 1 && (
          <button type="button" className="chip max-xl:hidden" onClick={closeQueue}>
            <LuX aria-hidden />
            Close Queue
          </button>
        )}
        <div className="-mr-2 ml-auto flex xl:hidden">
          <button
            type="button"
            className="icon-button"
            aria-label="Save as Playlist"
            title="Save as Playlist"
            disabled={empty}
            onClick={() => setNaming(true)}
          >
            <TbPlaylistAdd />
          </button>
          <Menu label="More for This Queue" items={more} />
        </div>
      </div>
      {about && <p className="mb-1 text-xs text-muted xl:hidden">{about}</p>}
      {empty ? (
        <p className="py-10 text-center text-muted">This queue is empty. Play or add some music.</p>
      ) : (
        <QueueList queue={queue} />
      )}
      {naming && (
        <NameDialog
          title="Save as Playlist"
          action="Save"
          onClose={() => setNaming(false)}
          onSave={async (name) => {
            await createPlaylist(name, trackIds);
            notify(`Saved as ${name}`);
          }}
        />
      )}
    </>
  );
};

const QueueList: FC<{ queue: Queue }> = ({ queue }) => {
  const reorder = useReorder(moveQueueItem);
  const menu = ({ track }: QueueItem, index: number): MenuItem[] => {
    const items: MenuItem[] = [
      { label: "Go to Album", icon: <LuDisc3 />, action: path.album(track.albumId) },
      { label: "Go to Artist", icon: <LuUserRound />, action: path.artist(track.artistId) },
    ];
    // Dragging needs a mouse.
    if (index > 0) {
      items.push({
        label: "Move Up",
        icon: <LuArrowUp />,
        action: () => moveQueueItem(index, index - 1),
      });
    }
    if (index < queue.items.length - 1) {
      items.push({
        label: "Move Down",
        icon: <LuArrowDown />,
        action: () => moveQueueItem(index, index + 1),
      });
    }
    items.push({
      label: "Remove From Queue",
      icon: <LuX />,
      action: () => removeQueueItem(index),
      className: "lg:hidden",
    });
    return items;
  };
  return (
    <ol>
      {queue.items.map((item, index) => {
        const { key, track } = item;
        return (
          <li
            key={key}
            data-track={track.id}
            className="song-row [contain-intrinsic-height:2.5rem] [content-visibility:auto]"
            {...reorder(index)}
          >
            <Grip />
            <button
              type="button"
              className="flex min-w-0 flex-1 items-center gap-3 self-stretch text-left"
              aria-current={index === queue.index || undefined}
              onClick={() => playQueueItem(index)}
            >
              <Artwork of="tracks" id={track.id} size={44} className="size-11 @2xl:size-7.5" />
              <span className="min-w-0 flex-1">
                <span className="block truncate max-lg:font-semibold">{track.title}</span>
                <span className="block truncate text-xs font-normal text-muted @2xl:hidden">
                  {track.artist}
                </span>
              </span>
              <span className="hidden flex-1 truncate text-muted @2xl:block">{track.artist}</span>
              <span className="hidden flex-1 truncate text-muted @2xl:block">{track.album}</span>
            </button>
            <span className="text-muted tabular-nums">{clock(track.durationMs / 1000)}</span>
            <button
              type="button"
              className="icon-button -mr-2 text-base max-lg:hidden"
              aria-label={`Remove ${track.title}`}
              onClick={() => removeQueueItem(index)}
            >
              <LuX />
            </button>
            <div className="row-menu -mr-2">
              <Menu label={`Actions for ${track.title}`} items={menu(item, index)} />
            </div>
          </li>
        );
      })}
    </ol>
  );
};

export default QueuePage;
