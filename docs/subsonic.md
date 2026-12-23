# Subsonic Players

Homebeats works with players that speak the Subsonic protocol. [ADR-009](./adr/009-subsonic-players.md) has the reasons behind it.

## Connect a Player

1. Make a player password in the web app under Settings, Devices and Subsonic (or with `POST /api/v1/player-password` and a session, not an access token). The answer has the username and the password, which is shown only once.
2. In the player, add a Subsonic server with the address of your Homebeats server (without `/rest`), that username, and that password.

Players that support OpenSubsonic API keys can use a personal access token instead.

Removing the password (`DELETE /api/v1/player-password`) signs out every player that uses the password. So does changing or recovering your account's password: make a new player password afterwards.

Use HTTPS. Players send their credentials with every request, in the address. Keep the query of `/rest` out of your reverse proxy's logs.

## Calls

| Area | Calls |
| --- | --- |
| Server | `ping`, `getLicense`, `getOpenSubsonicExtensions`, `tokenInfo`, `getUser` (your own), `getScanStatus`, `startScan` (administrators and managers) |
| Browse | `getMusicFolders`, `getIndexes`, `getMusicDirectory`, `getArtists`, `getArtist`, `getAlbum`, `getSong`, `getGenres` |
| Lists | `getAlbumList`, `getAlbumList2`, `getRandomSongs`, `getSongsByGenre` |
| Search | `search2`, `search3` (an empty query lists everything) |
| Playlists | `getPlaylists`, `getPlaylist`, `createPlaylist`, `updatePlaylist`, `deletePlaylist` |
| Media | `stream` and `download` (the original file, without transcoding), `getCoverArt`, `getLyrics`, `getLyricsBySongId` |
| Accepted without effect | `scrobble`: players cannot encrypt what they play, so it stays out of the [history](./adr/016-play-history.md) |
| Always empty | Favorites, now playing, top and similar songs, artist and album notes, bookmarks, shares, podcasts, internet radio |

Other calls answer with error 0 and a message. JSONP is not supported.
