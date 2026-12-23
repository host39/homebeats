import { useQuery } from "@tanstack/react-query";
import { fetchTrack } from "@web/api/library";
import { fileFormat } from "@web/format";
import { useHistoryState } from "@web/history/useHistory";
import type { FC } from "react";

/** "FLAC · 24 Bit, 96 kHz · Played 42 Times" */
export const Facts: FC<{ trackId: string }> = ({ trackId }) => {
  const track = useQuery({
    queryKey: ["library", "track", trackId],
    queryFn: () => fetchTrack(trackId),
  });
  const played = useHistoryState().plays.filter((play) => play.trackId === trackId).length;
  if (!track.data) return null;
  const { bitDepth, bitrateKbps, sampleRate } = track.data;
  const quality = [
    bitDepth ? `${bitDepth} Bit` : bitrateKbps && `${bitrateKbps} kbit/s`,
    sampleRate && `${(sampleRate / 1000).toLocaleString()} kHz`,
  ];
  const facts = [
    fileFormat(track.data),
    quality.filter(Boolean).join(", "),
    played > 0 && `Played ${played === 1 ? "Once" : `${played.toLocaleString()} Times`}`,
  ];
  return <p className="text-center text-xs text-muted">{facts.filter(Boolean).join(" · ")}</p>;
};
