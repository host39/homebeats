import type { AlbumResponse } from "@homebeats/contracts";
import { Artwork } from "@web/components/Artwork/Artwork";
import path from "@web/routes/path";
import type { FC } from "react";
import { Link } from "react-router-dom";

export const AlbumGrid: FC<{ albums: AlbumResponse[] }> = ({ albums }) => (
  <ul className="grid grid-cols-[repeat(auto-fill,minmax(8.75rem,1fr))] gap-x-4.5 gap-y-5">
    {albums.map((album) => (
      <li key={album.id} className="[contain-intrinsic-height:13rem] [content-visibility:auto]">
        <Link to={path.album(album.id)} className="group block">
          <Artwork of="albums" id={album.id} size={200} className="w-full group-hover:opacity-90" />
          <span className="mt-2 block truncate font-semibold">{album.title}</span>
          <span className="block truncate text-xs text-muted">
            {[album.artist, album.year].filter(Boolean).join(" · ")}
          </span>
        </Link>
      </li>
    ))}
  </ul>
);
