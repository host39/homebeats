# ADR-008: Tags, Artwork, and Lookups

## Status

Accepted

## Context

People need to correct tags, set covers, and find lyrics from any client, one track at a time on a phone and many at once on a larger screen. An edit has to look the same in every client and in other players that read the same files.

## Decision

### Edits Go Into the Files

[ADR-006](./006-music-library.md) makes the files the source of truth, so an edit writes the file's own tags and then the index. A download carries the edit with it.

- `PATCH /tracks` makes the same changes to 1 to 100 tracks. A field that is left out keeps its value and `null` clears it, so two people who edit different fields do not undo each other.
- The caller must be allowed to edit every track, or nothing changes. A file that cannot be written is reported and the others are still edited.
- The server edits a copy, reads it back, and swaps it in with a rename. A crash or a full disk leaves the old file, and a player that streams it keeps its open copy.
- A file with several kinds of tags gets the change in each, because players differ in which one they read.
- Editing never moves or renames a file, so exported playlists stay valid.

### Artwork

Covers are stored inside the files, in every track of an album. Reading prefers that cover and falls back to `cover`, `folder`, or `front` (JPEG or PNG) in the track's folder, as other servers do. New covers are JPEG or PNG with up to 5 MB. `?size=` returns a smaller copy for lists, made on request and cached by the client.

### Lookups

Tags come from MusicBrainz, covers from the Cover Art Archive, and lyrics from LRCLIB. All three are open to everyone without an account.

- A lookup only suggests. The person picks a result, and the client saves it through the same edit as a manual change.
- The server asks, not the client. The databases see the names being looked up and the server's address, never who asked.
- Nothing is looked up in the background. `MUSIC_LOOKUPS=false` turns lookups off.
- MusicBrainz accepts one request a second, which the server keeps to across all accounts.

## Consequences

### Positive

- Tags, covers, and `.lrc` lyrics work in any player that opens the files.
- Rebuilding the index loses no edit.

### Negative

- An edit rewrites whole files, which takes a moment on network disks. That is why a request takes at most 100 tracks.
- A cover repeated in each track of an album costs disk space.
- Tag formats differ in what they hold. A value that a secondary kind of tag cannot store is left out there.

## Alternatives Considered

| Alternative | Why rejected |
| --- | --- |
| One cover file for each folder | Wrong for folders that mix albums, and lost when a track is downloaded |
| Edits only in the database | Other players and downloads would not see them |
| Tagging matches automatically | A wrong match would silently replace tags that a person chose |

## References

- [ADR-007: Playlists and Lyrics](./007-playlists-and-lyrics.md)
- [MusicBrainz rate limiting](https://musicbrainz.org/doc/MusicBrainz_API/Rate_Limiting)
