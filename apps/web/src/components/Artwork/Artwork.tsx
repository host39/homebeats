import { withQuery } from "@web/api/client";
import type { ArtworkOf } from "@web/api/library";
import { API_URL } from "@web/config";
import { useTicket } from "@web/player/useTicket";
import { type FC, useState } from "react";
import { LuDisc3 } from "react-icons/lu";

/** Browsers keep covers for minutes. A new number in the address shows a changed one at once. */
let version = 0;

export function artworkChanged(): void {
  version += 1;
}

type ArtworkProps = {
  of: ArtworkOf;
  id: string;
  /** The side on the screen, in CSS pixels at most. */
  size: number;
  className?: string;
};

/** A cover, or a record where there is none. The name of the music stands next to it. */
export const Artwork: FC<ArtworkProps> = ({ of, id, size, className }) => {
  const ticket = useTicket();
  const path = withQuery(`/api/v1/${of}/${id}/artwork`, { size: size * 2, ticket, v: version });
  return <Cover src={ticket && `${API_URL}${path}`} className={className} />;
};

export const Cover: FC<{ src: string | undefined; className?: string }> = ({ src, className }) => {
  const [missing, setMissing] = useState<string>();
  return (
    <span
      className={`flex aspect-square shrink-0 items-center justify-center overflow-hidden rounded-sm bg-line/60 text-muted ${className ?? ""}`}
    >
      {src && missing !== src ? (
        <img
          src={src}
          alt=""
          loading="lazy"
          className="size-full object-cover"
          onError={() => setMissing(src)}
        />
      ) : (
        <LuDisc3 className="size-1/2 opacity-60" aria-hidden />
      )}
    </span>
  );
};
