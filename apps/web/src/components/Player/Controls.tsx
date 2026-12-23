import { Slider } from "@web/components/Form/Slider";
import { Popover } from "@web/components/Menu/Popover";
import { EqualizerView } from "@web/components/Player/EqualizerView";
import { openDialog } from "@web/components/Shell/openDialogs";
import { clock } from "@web/format";
import { useFavourite } from "@web/hooks/useFavourite";
import {
  cycleRepeat,
  seek,
  setVolume,
  skipNext,
  skipPrevious,
  toggleMute,
  togglePlay,
  toggleShuffle,
  usePlayer,
} from "@web/player/player";
import type { PlayerTrack } from "@web/player/queue";
import { setPreferences, usePreferences } from "@web/preferences";
import path from "@web/routes/path";
import type { FC } from "react";
import {
  LuChartNoAxesColumn,
  LuHeart,
  LuInfo,
  LuRepeat,
  LuRepeat1,
  LuShuffle,
} from "react-icons/lu";
import {
  MdAdjust,
  MdPause,
  MdPerson,
  MdPlayArrow,
  MdSkipNext,
  MdSkipPrevious,
  MdSms,
  MdVolumeDown,
  MdVolumeOff,
} from "react-icons/md";
import { TbPlaylistAdd } from "react-icons/tb";
import { Link, useLocation, useNavigate } from "react-router-dom";

/** The title, and where the song is from. */
export const NowPlayingText: FC<{ track: PlayerTrack }> = ({ track }) => {
  const problem = usePlayer((state) => state.problem);
  return (
    <div className="w-full text-center">
      <h2 className="line-clamp-2 text-[22px] leading-snug font-bold">{track.title}</h2>
      <p className="mt-1.5 flex flex-col items-center gap-1 text-sm text-muted">
        <Link
          className="inline-flex max-w-full items-center gap-2 hover:underline"
          to={path.artist(track.artistId)}
        >
          <MdPerson className="shrink-0 text-base" aria-label="Artist" />
          <span className="truncate">{track.artist}</span>
        </Link>
        <Link
          className="inline-flex max-w-full items-center gap-2 hover:underline"
          to={path.album(track.albumId)}
        >
          <MdAdjust className="shrink-0 text-base" aria-label="Album" />
          <span className="truncate">{track.album}</span>
        </Link>
      </p>
      {problem && (
        <p role="alert" className="mt-2 text-danger">
          {problem}
        </p>
      )}
    </div>
  );
};

const REPEAT_LABELS = { off: "Repeat", all: "Repeat All", one: "Repeat One" };

/** What to do with the song, and the order of the queue. */
export const SongActions: FC<{ track: PlayerTrack }> = ({ track }) => {
  const navigate = useNavigate();
  const { pathname } = useLocation();
  const { showLyrics } = usePreferences();
  const favourite = useFavourite(track.id);
  const shuffled = usePlayer((state) => state.queue.unshuffled !== null);
  const repeat = usePlayer((state) => state.repeat);
  const lyricsOpen = pathname === path.playing && showLyrics;
  return (
    <div className="flex w-full items-center">
      <button
        type="button"
        className="icon-button"
        aria-label="Favourite"
        title="Favourite"
        aria-pressed={favourite.on}
        disabled={!favourite.ready}
        onClick={favourite.toggle}
      >
        <LuHeart className={favourite.on ? "fill-current" : ""} />
      </button>
      <button
        type="button"
        className="icon-button"
        aria-label="Song Details"
        title="Song Details"
        onClick={() => openDialog({ name: "info", trackId: track.id })}
      >
        <LuInfo />
      </button>
      <button
        type="button"
        className="icon-button"
        aria-label="Add to Playlist"
        title="Add to Playlist"
        onClick={() => openDialog({ name: "playlist", trackId: track.id })}
      >
        <TbPlaylistAdd />
      </button>
      <button
        type="button"
        className="icon-button mr-auto text-fg!"
        aria-label="Lyrics"
        title="Lyrics"
        aria-pressed={lyricsOpen}
        onClick={() => {
          setPreferences({ showLyrics: !lyricsOpen });
          navigate(path.playing);
        }}
      >
        <MdSms />
      </button>
      <button
        type="button"
        className={`icon-button ${repeat === "one" ? "text-fg!" : ""}`}
        aria-label={REPEAT_LABELS[repeat]}
        title={REPEAT_LABELS[repeat]}
        aria-pressed={repeat !== "off"}
        onClick={cycleRepeat}
      >
        {repeat === "one" ? <LuRepeat1 /> : <LuRepeat />}
      </button>
      <button
        type="button"
        className="icon-button"
        aria-label="Shuffle"
        title="Shuffle"
        aria-pressed={shuffled}
        onClick={toggleShuffle}
      >
        <LuShuffle />
      </button>
    </div>
  );
};

export const Progress: FC = () => {
  const position = usePlayer((state) => state.position);
  const duration = usePlayer((state) => state.duration);
  return (
    <div className="flex w-full items-center gap-3.5 text-[13px] tabular-nums">
      <span>{clock(position)}</span>
      <Slider
        label="Position"
        text={`${clock(position)} of ${clock(duration)}`}
        value={Math.min(position, duration)}
        max={duration || 1}
        step={1}
        onChange={seek}
        className="flex-1"
      />
      <span>{clock(duration)}</span>
    </div>
  );
};

export const PlayButton: FC<{ className?: string }> = ({ className }) => {
  const playing = usePlayer((state) => state.playing);
  return (
    <button
      type="button"
      onClick={togglePlay}
      aria-label={playing ? "Pause" : "Play"}
      className={`icon-button ${className ?? ""}`}
    >
      {playing ? <MdPause /> : <MdPlayArrow />}
    </button>
  );
};

export const NextButton: FC<{ className?: string }> = ({ className }) => (
  <button
    type="button"
    className={`icon-button ${className ?? ""}`}
    aria-label="Next"
    onClick={skipNext}
  >
    <MdSkipNext />
  </button>
);

export const Transport: FC = () => (
  <div className="flex w-full items-center justify-between">
    <Volume />
    <button
      type="button"
      className="icon-button size-12 text-[34px]"
      aria-label="Previous"
      onClick={skipPrevious}
    >
      <MdSkipPrevious />
    </button>
    <PlayButton className="size-16 text-6xl" />
    <NextButton className="size-12 text-[34px]" />
    <Popover label="Equalizer" icon={<LuChartNoAxesColumn />} width={318} height={300}>
      <EqualizerView />
    </Popover>
  </div>
);

const Volume: FC = () => {
  const volume = usePlayer((state) => state.volume);
  const muted = usePlayer((state) => state.muted);
  const silent = muted || volume === 0;
  return (
    <Popover
      label="Volume"
      icon={silent ? <MdVolumeOff /> : <MdVolumeDown />}
      width={232}
      height={72}
    >
      <div className="flex items-center gap-2">
        <button
          type="button"
          className="icon-button"
          aria-label="Mute"
          aria-pressed={muted}
          onClick={toggleMute}
        >
          {silent ? <MdVolumeOff /> : <MdVolumeDown />}
        </button>
        <Slider
          label="Volume"
          text={`${Math.round(volume * 100)} percent`}
          value={muted ? 0 : volume}
          max={1}
          step={0.05}
          onChange={setVolume}
          className="flex-1"
        />
      </div>
    </Popover>
  );
};
