import { Artwork } from "@web/components/Artwork/Artwork";
import { clock } from "@web/format";
import { useSearch } from "@web/hooks/useSearch";
import { playTracks } from "@web/player/player";
import path from "@web/routes/path";
import { type FC, type ReactNode, useRef, useState } from "react";
import { LuSearch, LuUserRound } from "react-icons/lu";
import { useNavigate } from "react-router-dom";

/** How many of each kind show below the box. The search page has more. */
const SHOWN = 4;

/** The search in the top bar, with the best results right below it. */
export const SearchBox: FC = () => {
  const navigate = useNavigate();
  const form = useRef<HTMLFormElement>(null);
  const [text, setText] = useState("");
  const [open, setOpen] = useState(false);
  const { query, tracks, albums, artists, nothing } = useSearch(text);

  const leave = () => {
    setOpen(false);
    form.current?.querySelector("input")?.blur();
  };
  const pick = (action: () => void) => () => {
    leave();
    setText("");
    action();
  };

  return (
    <search>
      <form
        ref={form}
        className="relative w-75"
        onSubmit={(event) => {
          event.preventDefault();
          leave();
          navigate(`${path.search}?q=${encodeURIComponent(text.trim())}`);
        }}
        onFocus={() => setOpen(true)}
        onBlur={(event) => {
          if (!event.currentTarget.contains(event.relatedTarget)) setOpen(false);
        }}
        onKeyDown={(event) => {
          if (event.key === "Escape") leave();
        }}
      >
        <label className="flex h-9.5 items-center gap-2.5 rounded-full bg-canvas px-4 text-muted focus-within:outline-2 focus-within:outline-accent-strong">
          <LuSearch className="shrink-0 text-base" aria-hidden />
          <input
            data-search
            type="search"
            aria-label="Search"
            placeholder="Search"
            autoComplete="off"
            className="min-w-0 flex-1 bg-transparent text-fg placeholder:text-muted focus:outline-none"
            value={text}
            onChange={(event) => setText(event.currentTarget.value)}
          />
          <kbd className="key-cap bg-surface">Ctrl K</kbd>
        </label>
        {open && query !== "" && text.trim() !== "" && (
          <div className="popover-panel absolute top-full right-0 z-10 mt-1.5 w-96 p-2">
            {nothing && <p className="p-3 text-muted">Nothing matches “{query}”.</p>}
            <Group name="Songs" shown={tracks.length > 0}>
              {tracks.slice(0, SHOWN).map((track, index) => (
                <Result
                  key={track.id}
                  picture={<Artwork of="tracks" id={track.id} size={36} className="size-9" />}
                  title={track.title}
                  detail={track.artist}
                  end={clock(track.durationMs / 1000)}
                  onPick={pick(() => playTracks(tracks, index))}
                />
              ))}
            </Group>
            <Group name="Albums" shown={albums.length > 0}>
              {albums.slice(0, SHOWN).map((album) => (
                <Result
                  key={album.id}
                  picture={<Artwork of="albums" id={album.id} size={36} className="size-9" />}
                  title={album.title}
                  detail={[album.artist, album.year].filter(Boolean).join(" · ")}
                  onPick={pick(() => navigate(path.album(album.id)))}
                />
              ))}
            </Group>
            <Group name="Artists" shown={artists.length > 0}>
              {artists.slice(0, SHOWN).map((artist) => (
                <Result
                  key={artist.id}
                  picture={<LuUserRound className="mx-2 size-5 text-muted" aria-hidden />}
                  title={artist.name}
                  onPick={pick(() => navigate(path.artist(artist.id)))}
                />
              ))}
            </Group>
            {!nothing && (
              <button type="submit" className="list-row w-full text-accent-text">
                All Results
              </button>
            )}
          </div>
        )}
      </form>
    </search>
  );
};

const Group: FC<{ name: string; shown: boolean; children: ReactNode }> = ({
  name,
  shown,
  children,
}) =>
  shown && (
    <section aria-label={name} className="mb-1">
      <h2 className="px-2 py-1 text-xs font-semibold text-muted">{name}</h2>
      {children}
    </section>
  );

type ResultProps = {
  picture: ReactNode;
  title: string;
  detail?: string;
  end?: string;
  onPick: () => void;
};

const Result: FC<ResultProps> = ({ picture, title, detail, end, onPick }) => (
  <button type="button" className="list-row w-full text-left" onClick={onPick}>
    {picture}
    <span className="min-w-0 flex-1">
      <span className="block truncate font-semibold">{title}</span>
      {detail && <span className="block truncate text-xs text-muted">{detail}</span>}
    </span>
    <span className="text-xs text-muted tabular-nums">{end}</span>
  </button>
);
