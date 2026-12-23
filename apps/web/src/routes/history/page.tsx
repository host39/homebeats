import { describe } from "@web/api/client";
import { saveFile } from "@web/api/files";
import { fetchTrack } from "@web/api/library";
import { Artwork } from "@web/components/Artwork/Artwork";
import Button from "@web/components/Button/Button";
import { Choice } from "@web/components/Form/Choice";
import { Problem } from "@web/components/Form/Problem";
import { DeleteHistory } from "@web/components/History/DeleteHistory";
import { Unlock, Unproven } from "@web/components/History/Unlock";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { ListHeader } from "@web/components/Library/ListHeader";
import { notify } from "@web/components/Shell/Notices";
import { DefaultLoading } from "@web/components/Suspense/DefaultLoading";
import { day, plural } from "@web/format";
import { mostPlayed, onThisDay } from "@web/history/plays";
import { getHistory, syncHistory, useHistoryState } from "@web/history/useHistory";
import { useAsync } from "@web/hooks/useAsync";
import type { Play } from "@web/player/listening";
import { playTracks } from "@web/player/player";
import path from "@web/routes/path";
import { type FC, type ReactNode, useEffect, useMemo, useState } from "react";
import { LuDownload, LuTrash2, LuX } from "react-icons/lu";
import { Link } from "react-router-dom";

const VIEWS = { recent: "Recent", most: "Most Played", day: "On This Day" };
const PERIODS = { month: "4 Weeks", year: "12 Months", all: "All Time" };
const DAYS = { month: 28, year: 365, all: Number.POSITIVE_INFINITY };
const DAY_MS = 86_400_000;
const SHOWN = 100;

const HistoryPage: FC = () => {
  const { status, plays, unreadable, problem } = useHistoryState();
  const [view, setView] = useState<keyof typeof VIEWS>("recent");
  const [deleting, setDeleting] = useState(false);
  useEffect(syncHistory, []);
  const isOpen = status === "off" || status === "unlocked" || status === "loading";
  const save = () => {
    const text = JSON.stringify({ plays }, null, 2);
    saveFile(new Blob([text], { type: "application/json" }), "homebeats-history.json").catch(
      (error: unknown) => notify(describe(error))
    );
  };
  return (
    <>
      <PageTitle page="History" />
      <ListHeader title="History" detail={isOpen && plural(plays.length, "play")}>
        {isOpen && (
          <Button disabled={plays.length === 0} onClick={save}>
            <LuDownload aria-hidden />
            Export
          </Button>
        )}
        <Button
          variant="danger"
          disabled={status === "loading" || (isOpen && plays.length === 0 && unreadable === 0)}
          onClick={() => setDeleting(true)}
        >
          <LuTrash2 aria-hidden />
          Delete
        </Button>
      </ListHeader>
      <Problem text={problem} />
      <Notes />
      {status === "loading" && !problem && plays.length === 0 && <DefaultLoading />}
      {status === "locked" && <Unlock />}
      {status === "unproven" && <Unproven />}
      {isOpen && (status !== "loading" || plays.length > 0) && (
        <>
          <Choice label="View" options={VIEWS} value={view} onChange={setView} />
          <div className="mt-4">
            {view === "recent" && <Recent plays={plays} />}
            {view === "most" && <MostPlayed plays={plays} />}
            {view === "day" && (
              <PlaysByDay
                plays={onThisDay(plays, new Date())}
                empty="Nothing from this day in earlier years yet."
              />
            )}
          </div>
        </>
      )}
      {deleting && <DeleteHistory onClose={() => setDeleting(false)} />}
    </>
  );
};

/** Where the history is, and what is missing from it. */
const Notes: FC = () => {
  const { status, waiting, unreadable, older } = useHistoryState();
  const { busy, problem, run } = useAsync();
  return (
    <>
      {status === "off" && (
        <p className="mb-3 text-muted">
          This history is only on this device.{" "}
          <Link to={path.settings("history")} className="text-link">
            Turn on encryption
          </Link>{" "}
          to share it with your other devices without the server reading it.
        </p>
      )}
      {status === "unlocked" && waiting > 0 && (
        <p className="mb-3 text-muted">{plural(waiting, "play")} not encrypted and sent yet.</p>
      )}
      {status === "unlocked" && older > 0 && (
        <div className="mb-3 text-muted">
          <p>
            The server has an older copy of {plural(older, "part")} of the history, or parts that
            you deleted. They are left out. Take them only if the server was restored from a backup.
          </p>
          <Button
            className="mt-2"
            disabled={busy}
            onClick={() => void run(() => getHistory().useOlder())}
          >
            Take the Older Parts
          </Button>
          <Problem text={problem} />
        </div>
      )}
      {unreadable > 0 && (
        <p className="mb-3 text-muted">
          {plural(unreadable, "part")} of the history cannot be opened with your key. Deleting
          everything removes them too.
        </p>
      )}
    </>
  );
};

const Empty: FC<{ children: ReactNode }> = ({ children }) => (
  <p className="py-10 text-center text-sm text-muted">{children}</p>
);

const Recent: FC<{ plays: Play[] }> = ({ plays }) => (
  <PlaysByDay
    plays={plays}
    empty="Nothing yet. A song counts after half of it, or after four minutes."
  />
);

/** Shows a part of a long list, and more of it on request. */
function useMore<T>(items: T[]): [T[], ReactNode] {
  const [shown, setShown] = useState(SHOWN);
  const more = items.length > shown && (
    <Button className="mt-4" onClick={() => setShown(shown + SHOWN)}>
      Show More
    </Button>
  );
  return [items.slice(0, shown), more];
}

const PlaysByDay: FC<{ plays: Play[]; empty: string }> = ({ plays, empty }) => {
  const [shown, more] = useMore(plays);
  const { busy, problem, run } = useAsync();
  if (plays.length === 0) return <Empty>{empty}</Empty>;
  const days = new Map<string, Play[]>();
  for (const play of shown) {
    const name = day(new Date(play.at).toISOString());
    days.set(name, [...(days.get(name) ?? []), play]);
  }
  return (
    <>
      <Problem text={problem} />
      {[...days].map(([name, group]) => (
        <section key={name} className="mb-5">
          <h2 className="field-label mb-1">{name}</h2>
          <ol>
            {group.map((play) => (
              <SongRow
                key={play.id}
                song={play}
                detail={new Date(play.at).toLocaleTimeString(undefined, { timeStyle: "short" })}
              >
                <button
                  type="button"
                  className="icon-button"
                  aria-label={`Delete This Play of ${play.title}`}
                  title="Delete This Play"
                  disabled={busy}
                  onClick={() => void run(() => getHistory().remove(({ id }) => id === play.id))}
                >
                  <LuX />
                </button>
              </SongRow>
            ))}
          </ol>
        </section>
      ))}
      {more}
    </>
  );
};

const MostPlayed: FC<{ plays: Play[] }> = ({ plays }) => {
  const [period, setPeriod] = useState<keyof typeof PERIODS>("month");
  const songs = useMemo(() => {
    const start = Date.now() - DAYS[period] * DAY_MS;
    return mostPlayed(plays.filter(({ at }) => at >= start));
  }, [plays, period]);
  const [shown, more] = useMore(songs);
  return (
    <>
      <Choice label="Period" options={PERIODS} value={period} onChange={setPeriod} />
      {songs.length === 0 && <Empty>Nothing in this time.</Empty>}
      <ol className="mt-3">
        {shown.map((song) => (
          <SongRow key={song.trackId} song={song} detail={plural(song.count, "play")} />
        ))}
      </ol>
      {more}
    </>
  );
};

type SongRowProps = {
  song: { trackId: string; title: string; artist: string };
  detail: string;
  children?: ReactNode;
};

const SongRow: FC<SongRowProps> = ({ song, detail, children }) => {
  const play = async () => {
    try {
      playTracks([await fetchTrack(song.trackId)]);
    } catch (error) {
      notify(describe(error));
    }
  };
  return (
    <li className="song-row [contain-intrinsic-height:2.5rem] [content-visibility:auto]">
      <button
        type="button"
        onClick={play}
        className="flex min-w-0 flex-1 items-center gap-3 self-stretch text-left"
      >
        <Artwork of="tracks" id={song.trackId} size={44} className="size-10" />
        <span className="min-w-0">
          <span className="block truncate">{song.title}</span>
          <span className="block truncate text-xs font-normal text-muted">{song.artist}</span>
        </span>
      </button>
      <span className="text-muted tabular-nums">{detail}</span>
      {children}
    </li>
  );
};

export default HistoryPage;
