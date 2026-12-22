import { Artwork } from "@web/components/Artwork/Artwork";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { NowPlayingText, Progress, SongActions, Transport } from "@web/components/Player/Controls";
import { LyricsView } from "@web/components/Player/LyricsView";
import { usePlayer } from "@web/player/player";
import { current } from "@web/player/queue";
import { usePreferences } from "@web/preferences";
import path from "@web/routes/path";
import type { FC } from "react";
import { Link } from "react-router-dom";

/** The current song in large, with its lyrics. On a phone they take the place of the cover. */
const PlayingPage: FC = () => {
  const track = usePlayer((state) => current(state.queue)?.track);
  const { showLyrics } = usePreferences();
  if (!track) {
    return (
      <p className="py-16 text-center text-muted">
        <PageTitle page="Now Playing" />
        Nothing is playing. Pick something from the{" "}
        <Link to={path.albums} className="text-link">
          albums
        </Link>
        .
      </p>
    );
  }
  return (
    <div className="flex h-full min-h-[34rem] flex-col gap-3 px-6 py-5 lg:flex-row lg:justify-center lg:gap-14 lg:px-10">
      <PageTitle page={track.title} />
      <h1 className="sr-only">Now Playing</h1>
      {showLyrics && (
        <div className="min-h-0 flex-1 lg:order-last">
          <LyricsView key={track.id} trackId={track.id} />
        </div>
      )}
      <div
        className={`mx-auto flex w-full max-w-[520px] flex-col items-center gap-4 lg:mx-0 lg:flex-1 ${showLyrics ? "" : "flex-1 justify-evenly lg:justify-start"}`}
      >
        <Artwork
          of="tracks"
          id={track.id}
          size={520}
          className={`w-full max-w-[max(12rem,calc(100dvh-26rem))] ${showLyrics ? "max-lg:hidden" : ""}`}
        />
        <NowPlayingText track={track} />
        <SongActions track={track} />
        <Progress />
        <Transport />
      </div>
    </div>
  );
};

export default PlayingPage;
