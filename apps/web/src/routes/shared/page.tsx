import type { SharedTrackResponse } from "@homebeats/contracts";
import { useQuery } from "@tanstack/react-query";
import { openShare, sharedFile } from "@web/api/sharing";
import icon from "@web/assets/images/icon.svg";
import { Cover } from "@web/components/Artwork/Artwork";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { Loaded } from "@web/components/Suspense/Loaded";
import { clock, day, fileSize, plural } from "@web/format";
import { useSecretLink } from "@web/hooks/useSecretLink";
import { type FC, useState } from "react";
import { LuAudioLines, LuDownload, LuPlay } from "react-icons/lu";

/** What someone with a link sees. It needs no account, and shows nothing else of the server. */
const SharedPage: FC = () => {
  const link = useSecretLink();
  const music = useQuery({ queryKey: ["shared", link], queryFn: () => openShare(link) });
  const [index, setIndex] = useState<number>();
  const tracks = music.data?.tracks ?? [];
  const playing: SharedTrackResponse | undefined = tracks[index ?? 0];

  return (
    <main className="@container mx-auto min-h-dvh max-w-3xl px-5 py-6">
      <p className="mb-7 flex items-center gap-2.5 text-lg font-semibold">
        <img src={icon} alt="" className="size-8" />
        Homebeats
      </p>
      <Loaded of={music}>
        {music.data && (
          <>
            <PageTitle page={music.data.name} />
            <header className="mb-6 flex items-end gap-5">
              <Cover
                src={playing && `${sharedFile("artwork", playing.id, link)}&size=320`}
                className="size-32 sm:size-40"
              />
              <div className="min-w-0">
                <h1 className="page-heading">{music.data.name}</h1>
                <p className="mt-1 text-sm text-muted">
                  {plural(tracks.length, "Song")} · Available until {day(music.data.expiresAt)}
                </p>
              </div>
            </header>
            {playing && (
              // biome-ignore lint/a11y/useMediaCaption: this is music
              <audio
                key={`${index}-${playing.id}`}
                controls
                autoPlay={index !== undefined}
                src={sharedFile("stream", playing.id, link)}
                className="sticky top-2 mb-4 w-full"
                onEnded={() => {
                  const next = (index ?? 0) + 1;
                  if (next < tracks.length) setIndex(next);
                }}
              />
            )}
            <ol>
              {tracks.map((track, place) => (
                // A playlist can have a song twice, and the list never changes order.
                // biome-ignore lint/suspicious/noArrayIndexKey: places have no ids
                <li key={`${place}-${track.id}`} className="song-row">
                  <button
                    type="button"
                    className="flex min-w-0 flex-1 items-center gap-3 self-stretch text-left"
                    aria-label={`Play ${track.title}`}
                    aria-current={place === index || undefined}
                    onClick={() => setIndex(place)}
                  >
                    {place === index ? (
                      <LuAudioLines className="shrink-0 text-accent-text" aria-hidden />
                    ) : (
                      <LuPlay className="shrink-0 text-muted" aria-hidden />
                    )}
                    <span className="min-w-0">
                      <span className="block truncate">{track.title}</span>
                      <span className="block truncate text-xs font-normal text-muted">
                        {track.artist}
                      </span>
                    </span>
                  </button>
                  <span className="text-xs text-muted tabular-nums">
                    {clock(track.durationMs / 1000)}
                  </span>
                  {music.data.downloadable && (
                    <a
                      className="icon-button"
                      href={sharedFile("download", track.id, link)}
                      aria-label={`Download ${track.title}, ${fileSize(track.size)}`}
                    >
                      <LuDownload />
                    </a>
                  )}
                </li>
              ))}
            </ol>
          </>
        )}
      </Loaded>
    </main>
  );
};

export default SharedPage;
