import type { AlbumResponse } from "@homebeats/contracts";
import { Artwork } from "@web/components/Artwork/Artwork";
import { plural } from "@web/format";
import path from "@web/routes/path";
import type { FC } from "react";
import { Link } from "react-router-dom";

type AlbumGridProps = {
  albums: AlbumResponse[];
  /** Counts the songs below each cover, on a screen that names the artist already. */
  songs?: boolean;
};

export const AlbumGrid: FC<AlbumGridProps> = ({ albums, songs }) => (
  <ul className="grid grid-cols-[repeat(auto-fill,minmax(9rem,1fr))] gap-x-4 gap-y-5 lg:gap-x-4.5">
    {albums.map((album) => (
      <li key={album.id} className="[contain-intrinsic-height:13rem] [content-visibility:auto]">
        <Link to={path.album(album.id)} className="group block">
          <Artwork of="albums" id={album.id} size={200} className="w-full group-hover:opacity-90" />
          <span className="mt-2 block truncate font-semibold">{album.title}</span>
          <span className="block truncate text-xs text-muted">
            {songs ? (
              [album.year, plural(album.trackCount, "Song")].filter(Boolean).join(" · ")
            ) : (
              <>
                {album.artist}
                {album.year && <span className="max-xl:hidden"> · {album.year}</span>}
              </>
            )}
          </span>
        </Link>
      </li>
    ))}
  </ul>
);
