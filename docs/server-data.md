# Data on the Server

What a Homebeats server stores, field by field, and what is encrypted end to end. This page follows the schema and the code as of December 2026. Accounts, sessions and keys are in [RSAuth's page](https://github.com/atb00ker/rsauth/blob/main/docs/server-data.md).

The play history is the only part that can be encrypted end to end ([ADR-016](./adr/016-play-history.md)). It is off by default. Without it the history stays on the device that played the music, so the server never has a play that it can read.

## Encrypted End to End

| Data | Encrypted | Readable |
| --- | --- | --- |
| `history_chapters` | Plays: track with title and artist, start, and how long it was heard | Account, random id, random version, key id. Every chapter has the same size and no time. The number of chapters tells the number of plays in steps of about 300 |

## Readable for the Server

| Data | Fields | Why it is not encrypted |
| --- | --- | --- |
| Music files in `MUSIC_DIR` | Audio, tags, covers, lyrics files | One library for everybody, streamed, searched and edited on the server |
| `tracks`, `albums`, `artists` | Title, artist, album, genre, year, numbers, format, length, path, lyrics, search text | An index of the files |
| `tracks.uploaded_by` | Who added a track | Shown to people, and cleared when the account goes |
| `playlists`, `playlist_entries` | Name, owner, tracks and their order, "Favourites" included | Other players, assistants and shared links read them on the server |
| `shares` | Name, owner, what it opens, expiry | The link works without an account. The token is signed and not stored |
| `player_passwords` | Username | Players of the Subsonic protocol sign in with it |
| `player_passwords` | Password | Sealed by the server with `SECRET_KEY`, because the protocol needs the password itself |

## Where End-to-End Encryption Does Not Apply

| Case | Why |
| --- | --- |
| Playing music | The server sends the file and knows which one at that moment. It neither stores nor logs it: the request log names the route and not the track |
| Subsonic players | They cannot encrypt, so their plays are not in the history |
| Assistants ([MCP](./mcp.md)) | They read the library and playlists, never the history |
| [Look-ups](./adr/008-tags-artwork-and-lookups.md) | MusicBrainz, the Cover Art Archive and LRCLIB get the title and artist that somebody looks up, from the address of the server |
| Sign-in and administration | The server does these before anybody unlocks |

## Leftovers and Copies

- Turning encryption off moves the history to the device and deletes it from the server. Backups from before keep the sealed chapters.
- No version ever stored readable plays, so no old backup has any.

## Differences From the Design

None found.
