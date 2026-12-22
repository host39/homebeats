import type { TrackResponse } from "@homebeats/contracts";
import { Artwork } from "@web/components/Artwork/Artwork";
import type { MenuItem } from "@web/components/Menu/Menu";
import { TrackMenu } from "@web/components/Tracks/TrackMenu";
import { clock, day, fileFormat, fileName, fileSize } from "@web/format";
import { useReorder } from "@web/hooks/useReorder";
import { playTracks, togglePlay, usePlayer } from "@web/player/player";
import { current } from "@web/player/queue";
import path from "@web/routes/path";
import type { FC, ReactNode } from "react";
import { LuMusic } from "react-icons/lu";
import { Link } from "react-router-dom";

export type Row = {
  /** Unique in the list, where a track can stand twice. */
  key: string;
  track: TrackResponse;
};

type Column = "artist" | "album" | "added" | "size" | "format";

type TrackListProps = {
  rows: Row[];
  /** What stands before the name. A file goes by its file name. */
  lead?: "cover" | "place" | "number" | "file";
  /** Beside the name where there is room. Without room, the artist stands below the name. */
  columns: Column[];
  /** Entries before the usual ones of a row's menu. */
  menu?: (index: number) => MenuItem[];
  /** Lets rows be dragged to another place. */
  onMove?: (from: number, to: number) => void;
};

const NAMES: Record<Column, string> = {
  artist: "Artist",
  album: "Album",
  added: "Date Added",
  size: "Size",
  format: "Format",
};

/** The last columns wait for more room. */
const CELLS: Record<Column, string> = {
  artist: "hidden flex-1 truncate @2xl:block",
  album: "hidden flex-1 truncate @2xl:block",
  added: "hidden w-28 truncate @4xl:block",
  size: "hidden w-20 @xl:block",
  format: "hidden w-20 @xl:block",
};

function cell(column: Column, track: TrackResponse): ReactNode {
  switch (column) {
    case "artist":
      return (
        <Link to={path.artist(track.artistId)} className="hover:underline">
          {track.artist}
        </Link>
      );
    case "album":
      return (
        <Link to={path.album(track.albumId)} className="hover:underline">
          {track.album}
        </Link>
      );
    case "added":
      return day(track.addedAt);
    case "size":
      return fileSize(track.size);
    case "format":
      return fileFormat(track);
  }
}

/** Songs in order, as a table. Playing one queues the whole list. */
export const TrackList: FC<TrackListProps> = ({ rows, lead = "cover", columns, menu, onMove }) => {
  const playingId = usePlayer((state) => current(state.queue)?.track.id);
  const reorder = useReorder(onMove ?? (() => undefined));
  const start = (index: number, active: boolean) => {
    if (active) togglePlay();
    else
      playTracks(
        rows.map((row) => row.track),
        index
      );
  };
  const leads = {
    cover: (track: TrackResponse) => (
      <Artwork of="tracks" id={track.id} size={44} className="size-10 @2xl:size-8" />
    ),
    file: () => <LuMusic className="shrink-0 text-muted" aria-hidden />,
    place: (_: TrackResponse, index: number) => (
      <span className="w-6 shrink-0 text-muted tabular-nums">{index + 1}</span>
    ),
    number: (track: TrackResponse) => (
      <span className="w-6 shrink-0 text-muted tabular-nums">{track.trackNumber}</span>
    ),
  };
  return (
    <>
      <div className="song-head" aria-hidden>
        <span className="flex flex-[1.3] gap-3">
          <span className={{ cover: "w-8", file: "w-3.5", place: "w-6", number: "w-6" }[lead]}>
            {(lead === "place" || lead === "number") && "#"}
          </span>
          {lead === "file" ? "File" : "Title"}
        </span>
        {columns.map((column) => (
          <span key={column} className={CELLS[column]}>
            {NAMES[column]}
          </span>
        ))}
        <span className="w-12 text-right">Length</span>
        <span className="w-10" />
      </div>
      <ol>
        {rows.map(({ key, track }, index) => {
          const active = track.id === playingId;
          return (
            <li
              key={key}
              className="song-row [contain-intrinsic-height:2.5rem] [content-visibility:auto]"
              {...(onMove ? reorder(index) : {})}
            >
              <button
                type="button"
                onClick={() => start(index, active)}
                aria-current={active || undefined}
                className="flex min-w-0 flex-[1.3] items-center gap-3 self-stretch text-left"
              >
                {leads[lead](track, index)}
                <span className="min-w-0">
                  <span className="block truncate">
                    {lead === "file" ? fileName(track) : track.title}
                  </span>
                  {lead !== "file" && (
                    <span className="block truncate text-xs font-normal text-muted @2xl:hidden">
                      {track.artist}
                    </span>
                  )}
                </span>
              </button>
              {columns.map((column) => (
                <span key={column} className={`text-muted ${CELLS[column]}`}>
                  {cell(column, track)}
                </span>
              ))}
              <span className="w-12 text-right text-muted tabular-nums">
                {clock(track.durationMs / 1000)}
              </span>
              <TrackMenu track={track} before={menu?.(index)} />
            </li>
          );
        })}
      </ol>
    </>
  );
};

export function rows(tracks: TrackResponse[]): Row[] {
  return tracks.map((track) => ({ key: track.id, track }));
}
