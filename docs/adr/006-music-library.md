# ADR-006: Music Library

## Status

Accepted

## Context

Homebeats serves music files that people already own, on their own server. Files arrive by copying them into a folder and by uploads from clients. Players need to browse and search quickly, stream with seeking, and keep offline copies in step with the server.

## Decision

### Files Are the Source of Truth

All accounts share one music folder (`MUSIC_DIR`). The database is an index of it: every value of a track comes from the file's own tags, so a new scan rebuilds the library. `packages/media` is the only code that touches the folder.

- The server scans at startup, every `SCAN_INTERVAL_MINUTES`, and when a manager asks. Files whose size and modification time are unchanged are not opened.
- A moved file keeps its track, with playlists that will refer to it: the scan pairs a missing file with a new one by fingerprint (SHA-256 over the size and three samples of 64 KB).
- A missing file hides its track instead of deleting it, so a folder that comes back restores everything. A scan that finds an empty folder while tracks are known stops with `MUSIC_FOLDER_EMPTY`, because the likely cause is a disk that is not mounted.
- Symbolic links are not followed and hidden files are skipped.

### Uploads

The request body is the file, one request for each. The server writes it to `MUSIC_DIR/.homebeats/uploads`, reads its tags, and moves it to `Album Artist/Album/1-02 Title.ext`. A file whose bytes are already in that place is answered with the existing track. A different file with the same name gets a number. Nothing is ever overwritten.

### Rights

Everyone who is signed in can listen to everything and upload. People may delete what they uploaded. Managers and administrators may delete any track and start scans.

### Streaming and Media Tickets

Files are sent as they are, with HTTP range requests. The server never transcodes: clients get the original quality, and the image needs no codec.

An `<audio>` element and most native players cannot send an `Authorization` header. A signed-in client asks for a media ticket and adds it to the address (`?ticket=`). A ticket holds the session or access token it was made with, sealed with a key derived from `SECRET_KEY`. It opens only media routes and lasts 12 hours at most. The token inside is checked on every use, so signing out, a new password or a disabled account ends the ticket at once. Addresses with tickets are not logged with their query.

### Change Order

`library_state.revision` is one counter that every write increments first in its transaction. Writers take turns on that row, so a client that has seen a revision has seen every change before it. [Offline sync](./010-offline-downloads.md) builds on it.

## Consequences

### Positive

- The library outlives Homebeats: the files, their folders, and their tags stay usable in any other program.
- Losing the index costs a scan. Accounts and playlists are the data that needs a database backup.

### Negative

- A format that a client cannot play is not converted for it.
- Private collections inside one server are not possible. People who need them run separate servers.
- Files changed without a new size or modification time go unnoticed.

## Alternatives Considered

| Alternative | Why rejected |
| --- | --- |
| Tags only in the database | Edits would be locked into Homebeats and lost with its database |
| A folder for each account | Families share music; duplicates and sharing rules would come first and value later |
| Watching the folder for events | Unreliable on network shares and across container mounts, so a periodic scan is needed anyway |
| Session tokens in media addresses | An address ends up in histories and proxy logs, and a session opens the whole account |

## References

- [ADR-005: Authentication With rsauth](./005-authentication-with-rsauth.md)
- [Requirements](../product/requirements.md)
