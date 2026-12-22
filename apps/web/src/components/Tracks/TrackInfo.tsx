import type { TrackResponse } from "@homebeats/contracts";
import { Dialog } from "@web/components/Dialog/Dialog";
import { clock, day, fileFormat, fileSize } from "@web/format";
import type { FC } from "react";

function facts(track: TrackResponse): [string, string | number | null | false][] {
  const { trackNumber, discNumber, bitrateKbps, sampleRate, channels } = track;
  return [
    ["Title", track.title],
    ["Artist", track.artist],
    ["Album", track.album],
    ["Album Artist", track.albumArtist !== track.artist && track.albumArtist],
    ["Track", trackNumber],
    ["Disc", discNumber],
    ["Year", track.year],
    ["Genre", track.genre],
    ["Length", clock(track.durationMs / 1000)],
    ["Format", fileFormat(track)],
    ["Bitrate", bitrateKbps && `${bitrateKbps} kbit/s`],
    ["Sample Rate", sampleRate && `${(sampleRate / 1000).toLocaleString()} kHz`],
    ["Channels", channels],
    ["Size", fileSize(track.size)],
    ["File", track.path],
    ["Date Added", day(track.addedAt)],
  ];
}

export const TrackInfo: FC<{ track: TrackResponse; onClose: () => void }> = ({
  track,
  onClose,
}) => (
  <Dialog title="Song Details" onClose={onClose}>
    <dl className="grid grid-cols-[auto_1fr] gap-x-6 gap-y-2.5">
      {facts(track)
        .filter(([, value]) => value)
        .map(([name, value]) => (
          <div key={name} className="col-span-2 grid grid-cols-subgrid">
            <dt className="text-muted">{name}</dt>
            <dd className="wrap-anywhere">{value}</dd>
          </div>
        ))}
    </dl>
  </Dialog>
);
