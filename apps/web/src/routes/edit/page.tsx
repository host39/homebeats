import type { TrackResponse } from "@homebeats/contracts";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { fetchTrack, fetchTracks, WHOLE } from "@web/api/library";
import { fetchEntries } from "@web/api/playlists";
import Button from "@web/components/Button/Button";
import { Field } from "@web/components/Form/Field";
import { Switch } from "@web/components/Form/Switch";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { ListHeader } from "@web/components/Library/ListHeader";
import { Loaded } from "@web/components/Suspense/Loaded";
import { plural } from "@web/format";
import {
  commonValues,
  editOne,
  type LyricsResult,
  type Result,
  SHARED_FIELDS,
} from "@web/library/batch";
import { type TagName, tagChanges } from "@web/library/tags";
import path from "@web/routes/path";
import { type FC, useEffect, useRef, useState } from "react";
import { useNavigate, useSearchParams } from "react-router-dom";

async function load(params: URLSearchParams): Promise<TrackResponse[]> {
  const playlist = params.get("playlist");
  const songs = params.get("songs");
  if (songs) return Promise.all(songs.split(",").map(fetchTrack));
  if (playlist) {
    const tracks = (await fetchEntries(playlist)).map((entry) => entry.track);
    // A song can stand in a playlist twice.
    return [...new Map(tracks.map((track) => [track.id, track])).values()];
  }
  const of = {
    albumId: params.get("album") ?? undefined,
    artistId: params.get("artist") ?? undefined,
    folder: params.get("folder") ?? undefined,
  };
  return (await fetchTracks({ ...of, ...WHOLE })).items;
}

const EditPage: FC = () => {
  const [params] = useSearchParams();
  const tracks = useQuery({
    queryKey: ["edit", params.toString()],
    queryFn: () => load(params),
    // The songs stay as they were while they change one by one.
    staleTime: Number.POSITIVE_INFINITY,
    gcTime: 0,
  });
  const changeable = tracks.data?.filter((track) => track.changeable) ?? [];
  return (
    <Loaded
      of={tracks}
      empty={changeable.length === 0 && "There is nothing here that you may change."}
    >
      <EditSongs tracks={changeable} />
    </Loaded>
  );
};

const LYRICS: Record<LyricsResult, string> = {
  has: "Has Lyrics",
  found: "Found Online",
  none: "None Found",
};

/** One set of tags for many songs, with a preview and a result for each of them. */
const EditSongs: FC<{ tracks: TrackResponse[] }> = ({ tracks }) => {
  const navigate = useNavigate();
  const client = useQueryClient();
  const [before] = useState(() => commonValues(tracks));
  const [values, setValues] = useState(before);
  const [withLyrics, setWithLyrics] = useState(false);
  const [left, setLeft] = useState<ReadonlySet<string>>(new Set());
  const [results, setResults] = useState<ReadonlyMap<string, Result>>(new Map());
  const [running, setRunning] = useState(false);
  /** Leaving the screen ends the work after the song it is at. */
  const stopped = useRef(false);
  useEffect(() => {
    stopped.current = false;
    return () => {
      stopped.current = true;
    };
  }, []);

  const albums = new Set(tracks.map((track) => track.albumId));
  const changes = tagChanges(before, values);
  const changed = SHARED_FIELDS.filter(({ name }) => name in changes);
  const chosen = tracks.filter((track) => !left.has(track.id));
  // Songs that are done are not written again.
  const waiting = chosen.filter((track) => results.get(track.id)?.status !== "done");
  const done = chosen.length - waiting.length;
  const failed = [...results.values()].filter(({ status }) => status === "failed").length;
  const finished = !running && results.size > 0 && waiting.length === 0;

  const apply = async () => {
    setRunning(true);
    const set = (id: string, result: Result) =>
      setResults((earlier) => new Map(earlier).set(id, result));
    for (const track of waiting) {
      if (stopped.current) break;
      set(track.id, { status: "running" });
      set(track.id, await editOne(track, changes, withLyrics));
    }
    setRunning(false);
    for (const topic of ["library", "playlists", "lyrics"]) {
      void client.invalidateQueries({ queryKey: [topic] });
    }
  };

  const leave = () => {
    // A new name can make it another album.
    const [first] = [...results.values()].flatMap((entry) =>
      entry.status === "done" ? [entry.track] : []
    );
    if (first) navigate(path.album(first.albumId), { replace: true });
    else navigate(-1);
  };
  const place = (name: TagName) =>
    before[name] === "" && tracks.length > 1 ? "Keep Each Song's Own" : undefined;

  return (
    <>
      <PageTitle page="Edit Tags" />
      <ListHeader
        title={`Edit ${plural(tracks.length, "Song")}${albums.size === 1 ? `, ${tracks[0]?.album}` : ""}`}
        back={path.albums}
      >
        {finished ? (
          <Button variant="primary" onClick={leave}>
            Done
          </Button>
        ) : (
          <>
            <button type="button" className="quiet-button" onClick={leave}>
              {running ? "Stop" : "Cancel"}
            </button>
            <Button
              type="submit"
              form="edit-songs"
              variant="primary"
              disabled={running || waiting.length === 0 || (changed.length === 0 && !withLyrics)}
            >
              {failed > 0 && !running ? "Try Again for" : "Apply to"}{" "}
              {plural(waiting.length, "Song")}
            </Button>
          </>
        )}
      </ListHeader>
      <div className="flex flex-col gap-6 @4xl:flex-row">
        <form
          id="edit-songs"
          className="@4xl:w-80 @4xl:shrink-0 @4xl:border-r @4xl:border-line @4xl:pr-6"
          onSubmit={(event) => {
            event.preventDefault();
            void apply();
          }}
        >
          <fieldset disabled={running || done > 0} className="flex flex-col gap-3">
            <p className="text-xs text-muted">Only the Fields You Change Are Written</p>
            {SHARED_FIELDS.map(({ name, label, numeric }) => (
              <Field
                key={name}
                label={label}
                type={numeric ? "number" : "text"}
                min={numeric ? 1 : undefined}
                placeholder={place(name)}
                value={values[name]}
                onChange={(event) => setValues({ ...values, [name]: event.currentTarget.value })}
              />
            ))}
            <Switch
              label="Fetch Lyrics for Songs Without Them"
              checked={withLyrics}
              onChange={setWithLyrics}
            />
          </fieldset>
        </form>
        <section className="min-w-0 flex-1" aria-label="Preview">
          <h2 className="section-heading">Preview</h2>
          <div className="overflow-x-auto">
            <table className="w-full text-left">
              <thead className="text-xs text-muted">
                <tr className="h-9 border-b border-line">
                  <th className="w-10 px-2">
                    <span className="sr-only">Change It</span>
                  </th>
                  <th className="px-2">Song</th>
                  {changed.map(({ name, label }) => (
                    <th key={name} className="px-2">
                      {label}
                    </th>
                  ))}
                  {withLyrics && <th className="px-2">Lyrics</th>}
                  <th className="px-2">Result</th>
                </tr>
              </thead>
              <tbody>
                {tracks.map((track) => {
                  const result = results.get(track.id);
                  const isChosen = !left.has(track.id);
                  return (
                    <tr key={track.id} className="h-10 border-b border-line">
                      <td className="px-2">
                        <input
                          type="checkbox"
                          className="checkbox block"
                          aria-label={`Change ${track.title}`}
                          checked={isChosen}
                          disabled={running || result?.status === "done"}
                          onChange={() => {
                            const next = new Set(left);
                            if (!next.delete(track.id)) next.add(track.id);
                            setLeft(next);
                          }}
                        />
                      </td>
                      <td className="px-2">{track.title}</td>
                      {changed.map(({ name }) => (
                        <td key={name} className="px-2">
                          <Change
                            from={String(track[name] ?? "")}
                            to={isChosen ? values[name].trim() : String(track[name] ?? "")}
                          />
                        </td>
                      ))}
                      {withLyrics && (
                        <td className="px-2 text-muted">
                          {result?.status === "done" && result.lyrics && LYRICS[result.lyrics]}
                        </td>
                      )}
                      <td className="px-2">{isChosen && <ResultText result={result} />}</td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          </div>
          {results.size > 0 && (
            <div className="mt-4 flex items-center gap-3">
              <progress
                className="progress flex-1"
                value={done + failed}
                max={chosen.length}
                aria-label="Progress"
              />
              <p role="status" className="text-muted">
                {done} of {chosen.length} Written
                {failed > 0 && `, ${failed} Failed`}
              </p>
            </div>
          )}
        </section>
      </div>
    </>
  );
};

const Change: FC<{ from: string; to: string }> = ({ from, to }) =>
  from === to ? (
    from
  ) : (
    <>
      {from && <del className="mr-1.5 text-muted">{from}</del>}
      {to ? <ins className="no-underline">{to}</ins> : <span className="text-muted">Removed</span>}
    </>
  );

const ResultText: FC<{ result: Result | undefined }> = ({ result }) => {
  if (!result) return <span className="text-muted">Waiting</span>;
  if (result.status === "running") return <span className="text-muted">Writing</span>;
  if (result.status === "failed") return <span className="text-danger">{result.problem}</span>;
  return <span className="text-ok">Done</span>;
};

export default EditPage;
