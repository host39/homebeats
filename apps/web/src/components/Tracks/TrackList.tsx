import type { TrackResponse } from "@homebeats/contracts";
import { Artwork } from "@web/components/Artwork/Artwork";
import type { MenuItem } from "@web/components/Menu/Menu";
import { TrackMenu } from "@web/components/Tracks/TrackMenu";
import { clock, day, fileFormat, fileName, fileSize } from "@web/format";
import { useKeptTracks } from "@web/hooks/useKeep";
import { useReorder } from "@web/hooks/useReorder";
import { playTracks, togglePlay, usePlayer } from "@web/player/player";
import { current } from "@web/player/queue";
import path from "@web/routes/path";
import type { FC, ReactNode } from "react";
import { LuChartNoAxesColumn, LuCircleArrowDown, LuEqual, LuMusic } from "react-icons/lu";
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
  /** Marks songs that are on this device. */
  showKept?: boolean;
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

/** Shows a mouse that the row can be dragged. The row's menu does the same for the rest. */
export const Grip: FC<{ className?: string }> = ({ className = "" }) => (
  <LuEqual
    className={`hidden shrink-0 cursor-grab text-base text-muted pointer-fine:block ${className}`}
    aria-hidden
  />
);

/** Songs in order, as a table. Playing one queues the whole list. */
export const TrackList: FC<TrackListProps> = ({
  rows,
  lead = "cover",
  columns,
  menu,
  onMove,
  showKept,
}) => {
  const playingId = usePlayer((state) => current(state.queue)?.track.id);
  const kept = useKeptTracks();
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
      <Artwork of="tracks" id={track.id} size={44} className="size-11 @2xl:size-7.5" />
    ),
    file: () => <LuMusic className="shrink-0 text-muted max-lg:mx-1 max-lg:text-lg" aria-hidden />,
    place: (_: TrackResponse, index: number) => (
      <span className="w-6 shrink-0 text-muted tabular-nums">{index + 1}</span>
    ),
    number: (track: TrackResponse) => (
      <span className="w-6 shrink-0 text-muted tabular-nums">
        {track.id === playingId ? (
          <LuChartNoAxesColumn className="text-base" aria-label="Playing" />
        ) : (
          track.trackNumber
        )}
      </span>
    ),
  };
  return (
    <>
      <div className="song-head" aria-hidden>
        {onMove && <Grip className="invisible" />}
        <span className="flex flex-[1.3] gap-3">
          <span className={{ cover: "w-7.5", file: "w-3.5", place: "w-6", number: "w-6" }[lead]}>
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
        {showKept && kept.size > 0 && <span className="w-4" />}
        <span className="-mr-2 w-10" />
      </div>
      <ol>
        {rows.map(({ key, track }, index) => {
          const active = track.id === playingId;
          return (
            <li
              key={key}
              data-track={track.id}
              className="song-row [contain-intrinsic-height:2.5rem] [content-visibility:auto]"
              {...(onMove ? reorder(index) : {})}
            >
              {onMove && <Grip />}
              <button
                type="button"
                onClick={() => start(index, active)}
                aria-current={active || undefined}
                className="flex min-w-0 flex-[1.3] items-center gap-3 self-stretch text-left"
              >
                {leads[lead](track, index)}
                <span className="min-w-0">
                  <span
                    className={`block truncate ${lead === "number" ? "" : "max-lg:font-semibold"}`}
                  >
                    {lead === "file" ? fileName(track) : track.title}
                  </span>
                  {lead !== "number" && (
                    <span className="block truncate text-xs font-normal text-muted @2xl:hidden">
                      {lead === "file" ? clock(track.durationMs / 1000) : track.artist}
                    </span>
                  )}
                </span>
              </button>
              {columns.map((column) => (
                <span key={column} className={`text-muted ${CELLS[column]}`}>
                  {cell(column, track)}
                </span>
              ))}
              <span
                className={`w-12 text-right text-muted tabular-nums ${lead === "file" ? "max-lg:hidden" : ""}`}
              >
                {clock(track.durationMs / 1000)}
              </span>
              {showKept && kept.has(track.id) && (
                <LuCircleArrowDown
                  className="shrink-0 text-base text-ok"
                  aria-label="On This Device"
                />
              )}
              <div className="row-menu -mr-2">
                <TrackMenu track={track} before={menu?.(index)} />
              </div>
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
