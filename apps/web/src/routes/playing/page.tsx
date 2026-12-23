import { Artwork } from "@web/components/Artwork/Artwork";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { Cards } from "@web/components/Player/Cards";
import { NowPlayingText, Progress, SongActions, Transport } from "@web/components/Player/Controls";
import { Facts } from "@web/components/Player/Facts";
import { LyricsView } from "@web/components/Player/LyricsView";
import { useMedia } from "@web/hooks/useMedia";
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
  const isLarge = useMedia("(width >= 80rem)");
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
    <div className="playing" data-lyrics={showLyrics || undefined}>
      <PageTitle page={track.title} />
      <h1 className="sr-only">Now Playing</h1>
      <Artwork of="tracks" id={track.id} size={520} className="playing-art" />
      <div className="playing-text">
        <NowPlayingText track={track} />
      </div>
      {showLyrics && (
        <div className="playing-lyrics">
          <LyricsView key={track.id} trackId={track.id} />
        </div>
      )}
      <div className="playing-controls">
        <SongActions track={track} />
        <Progress />
        <Transport />
        {isLarge && <Facts trackId={track.id} />}
      </div>
      {isLarge && (
        <div className="playing-cards">
          <Cards track={track} />
        </div>
      )}
    </div>
  );
};

export default PlayingPage;
