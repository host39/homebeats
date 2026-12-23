import type { TrackResponse } from "@homebeats/contracts";
import Button from "@web/components/Button/Button";
import { playTracks, shuffleTracks } from "@web/player/player";
import type { FC } from "react";
import { LuShuffle } from "react-icons/lu";
import { MdPlayArrow } from "react-icons/md";

type PlayAllProps = { tracks: TrackResponse[]; label?: string };

export const PlayAll: FC<PlayAllProps> = ({ tracks, label = "Play" }) => (
  <Button variant="primary" disabled={tracks.length === 0} onClick={() => playTracks(tracks)}>
    <MdPlayArrow className="-ml-1 text-lg" aria-hidden />
    {label}
  </Button>
);

/** Only its icon on a phone. */
export const ShuffleAll: FC<{ tracks: TrackResponse[]; className?: string }> = ({
  tracks,
  className,
}) => (
  <Button
    className={className}
    disabled={tracks.length === 0}
    onClick={() => shuffleTracks(tracks)}
    aria-label="Shuffle"
  >
    <LuShuffle aria-hidden />
    <span className="max-lg:hidden">Shuffle</span>
  </Button>
);
