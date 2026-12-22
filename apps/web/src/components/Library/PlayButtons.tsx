import type { TrackResponse } from "@homebeats/contracts";
import Button from "@web/components/Button/Button";
import { playTracks, shuffleTracks } from "@web/player/player";
import type { FC } from "react";
import { LuPlay, LuShuffle } from "react-icons/lu";

export const PlayButtons: FC<{ tracks: TrackResponse[] }> = ({ tracks }) => (
  <>
    <Button variant="primary" disabled={tracks.length === 0} onClick={() => playTracks(tracks)}>
      <LuPlay aria-hidden />
      Play
    </Button>
    <Button disabled={tracks.length === 0} onClick={() => shuffleTracks(tracks)}>
      <LuShuffle aria-hidden />
      Shuffle
    </Button>
  </>
);
