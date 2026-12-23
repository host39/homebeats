import type { ArtistResponse } from "@homebeats/contracts";
import { plural } from "@web/format";
import path from "@web/routes/path";
import type { FC } from "react";
import { LuUserRound } from "react-icons/lu";
import { NavLink } from "react-router-dom";

export const ArtistList: FC<{ artists: ArtistResponse[] }> = ({ artists }) => (
  <ul>
    {artists.map((artist) => (
      <li key={artist.id} className="[contain-intrinsic-height:3.5rem] [content-visibility:auto]">
        <NavLink to={path.artist(artist.id)} className="list-row min-h-14 max-xl:px-0">
          <span className="flex size-10 shrink-0 items-center justify-center rounded-full bg-canvas text-lg text-muted">
            <LuUserRound aria-hidden />
          </span>
          <span className="min-w-0">
            <span className="block truncate font-semibold">{artist.name}</span>
            <span className="block text-xs text-muted">
              {plural(artist.albumCount, "Album")} · {plural(artist.trackCount, "Song")}
            </span>
          </span>
        </NavLink>
      </li>
    ))}
  </ul>
);
