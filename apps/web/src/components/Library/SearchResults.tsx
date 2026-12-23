import type { SearchResponse } from "@homebeats/contracts";
import { Artwork } from "@web/components/Artwork/Artwork";
import { clock } from "@web/format";
import { playTracks } from "@web/player/player";
import { setPreferences } from "@web/preferences";
import path from "@web/routes/path";
import type { FC, ReactNode } from "react";
import { LuAlignLeft, LuFolder, LuUserRound } from "react-icons/lu";
import { useNavigate } from "react-router-dom";

type SearchResultsProps = {
  results: SearchResponse;
  /** The most of each kind. */
  most?: number;
  /** Runs before something opens or plays. */
  onPick?: () => void;
};

/** What the search found, in groups. */
export const SearchResults: FC<SearchResultsProps> = ({ results, most = 20, onPick }) => {
  const navigate = useNavigate();
  const pick = (action: () => void) => () => {
    onPick?.();
    action();
  };
  const { tracks, albums, artists, folders, lyrics } = results;
  return (
    <>
      <Group name="Songs" shown={tracks.length > 0}>
        {tracks.slice(0, most).map((track, index) => (
          <Result
            key={track.id}
            trackId={track.id}
            picture={<Artwork of="tracks" id={track.id} size={44} className="size-11 lg:size-9" />}
            title={track.title}
            detail={
              <>
                {track.artist}
                <span className="max-lg:hidden"> · {track.album}</span>
              </>
            }
            end={clock(track.durationMs / 1000)}
            onPick={pick(() => playTracks(tracks, index))}
          />
        ))}
      </Group>
      <Group name="Albums" shown={albums.length > 0}>
        {albums.slice(0, most).map((album) => (
          <Result
            key={album.id}
            picture={<Artwork of="albums" id={album.id} size={44} className="size-11 lg:size-9" />}
            title={album.title}
            detail={[album.artist, album.year].filter(Boolean).join(" · ")}
            onPick={pick(() => navigate(path.album(album.id)))}
          />
        ))}
      </Group>
      <Group name="Artists" shown={artists.length > 0}>
        {artists.slice(0, most).map((artist) => (
          <Result
            key={artist.id}
            picture={<LuUserRound className="size-5 text-muted" aria-hidden />}
            title={artist.name}
            onPick={pick(() => navigate(path.artist(artist.id)))}
          />
        ))}
      </Group>
      <Group name="Folders" shown={folders.length > 0}>
        {folders.slice(0, most).map((folder) => (
          <Result
            key={folder.path}
            picture={<LuFolder className="size-5 text-muted" aria-hidden />}
            text={["Music", ...folder.path.split("/")].join(" / ")}
            onPick={pick(() => navigate(path.folder(folder.path)))}
          />
        ))}
      </Group>
      <Group name="Lyrics" shown={lyrics.length > 0}>
        {lyrics.slice(0, most).map(({ track, line }) => (
          <Result
            key={track.id}
            trackId={track.id}
            picture={<LuAlignLeft className="size-5 text-muted" aria-hidden />}
            text={`“${line}”`}
            detail={`${track.title} · ${track.artist}`}
            onPick={pick(() => {
              setPreferences({ showLyrics: true });
              playTracks([track]);
              navigate(path.playing);
            })}
          />
        ))}
      </Group>
    </>
  );
};

const Group: FC<{ name: string; shown: boolean; children: ReactNode }> = ({
  name,
  shown,
  children,
}) =>
  shown && (
    <section aria-label={name} className="mb-2">
      <h2 className="px-2 py-1 text-xs font-semibold text-muted max-lg:px-0">{name}</h2>
      {children}
    </section>
  );

type ResultProps = {
  picture: ReactNode;
  /** The name of something, or a line of text. */
  title?: string;
  text?: string;
  detail?: ReactNode;
  end?: string;
  trackId?: string;
  onPick: () => void;
};

const Result: FC<ResultProps> = ({ picture, title, text, detail, end, trackId, onPick }) => (
  <button
    type="button"
    data-track={trackId}
    className="list-row w-full text-left max-lg:min-h-15 max-lg:px-0"
    onClick={onPick}
  >
    {picture}
    <span className="min-w-0 flex-1">
      <span className={`block truncate ${title ? "font-semibold" : ""}`}>{title ?? text}</span>
      {detail && <span className="block truncate text-xs text-muted">{detail}</span>}
    </span>
    <span className="text-xs text-muted tabular-nums">{end}</span>
  </button>
);
