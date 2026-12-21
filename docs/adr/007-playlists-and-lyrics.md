# ADR-007: Playlists and Lyrics

## Status

Accepted

## Context

A playlist made on one device has to appear on the others, and two devices may edit it at the same time. Playlists and lyrics also have to leave Homebeats in formats that other players read.

## Decision

### Playlists

- A playlist belongs to one account. Other accounts, managers included, cannot see it.
- Playlists live in the database, since they belong to people and not to the music folder.
- Each place in a playlist is an entry with its own id. Edits are small steps on entries: add at the end, remove one, move one in front of another. Two devices that edit at once both get their change, without versions to compare or conflicts to solve.
- Every edit gives the playlist a new `revision` from the [library's counter](./006-music-library.md#change-order). A device lists the playlists and loads the entries of those whose revision differs from its own.
- A track whose file is missing is left out of its playlists and returns to its place with the file. Deleting a track removes its entries.

### M3U

Export writes extended M3U in UTF-8 with paths relative to the music folder. Saved in that folder, or in any copy of it, the file plays without Homebeats.

Import accepts paths from other programs and systems. The longest matching end of a path decides, ignoring case. A path that matches several tracks equally well is reported as unmatched, not guessed.

### Lyrics

Lyrics are an `.lrc` file beside the track with the same name, which many players pick up. Without that file, the lyrics in the track's own tags are shown. Text without time stamps is kept in the same file as plain lyrics. The rights are those of the track: its uploader and managers can edit.

## Consequences

### Positive

- Playlists and lyrics can be taken elsewhere at any time.
- Editing needs a connection only for the moment of the edit, and a repeated load brings any device up to date.

### Negative

- Devices learn of changes when they ask, not at once.
- Shared or public playlists need a decision of their own.

## Alternatives Considered

| Alternative | Why rejected |
| --- | --- |
| Replace the whole playlist on each edit | The later device silently undoes the earlier one, or people have to solve conflicts |
| Playlists as M3U files in the music folder | No owner, and every move of a file breaks a path |
| Lyrics in the database | Other players would not see them |

## References

- [ADR-006: Music Library](./006-music-library.md)
- [Requirements](../product/requirements.md)
