# ADR-010: Offline Downloads

## Status

Accepted

## Context

People want their music without a connection, in the original files, in a folder they can open. Copies have to follow the library by themselves, on phones that stop apps at any moment and on drives that come and go.

## Decision

### Following the Library

`GET /changes` returns tracks that are new or changed and ids that are gone, in the order of `library_state.revision` ([ADR-006](./006-music-library.md#change-order)), with a cursor for the next request. New lyrics count as a change of their track.

- A cursor names the index it belongs to. After a rebuilt or restored database the server answers from the start and says so, and the device forgets what it knew.
- `removed_tracks` remembers deleted tracks. A track whose file is missing is reported as gone too, and as new when it returns.
- Playlists carry their own revision, so a device loads only the ones that changed.

### Copies on the Device

`packages/offline` does the work for every native app. The apps add only the settings, the sign-in, and the moment to sync.

- **What**: everything by default, or chosen artists, albums, playlists, and tracks, or nothing for streaming only. Each device decides for itself.
- **Where**: `Album Artist/Album/1-02 Title.flac` in a folder the person can change. Moving the setting moves the copies. Lyrics lie beside them as `.lrc`.
- **Files, not a cache**: a copy is the server's own file, with its time, and plays in any program.
- **Other people's files are safe**: the app replaces and deletes only files it downloaded that nobody changed since. A taken name gets a number.
- **Interruptions**: a download is written to `.homebeats`, checked for its size, and then renamed. A stopped sync continues with the next one, and copies are recognized by place, size, and time even when the device's index is lost.
- **A missing drive** stops the sync with a message instead of filling another disk.

The web app streams. A browser cannot keep files in a folder the person can open.

## Consequences

### Positive

- The same tested code keeps copies on every native platform.
- A sync without changes costs two small requests and a look at each file.

### Negative

- An edited tag downloads the whole file again, because the edit is in the file.
- `removed_tracks` grows with every deleted track, by a few bytes each.
- A download that breaks off starts over. Music files are small enough for that.

## Alternatives Considered

| Alternative | Why rejected |
| --- | --- |
| Comparing full track lists | Costs megabytes for each sync of a large library |
| Selection stored on the server | A phone and a desktop have different space |
| Syncing the server's own folder layout | It can be anything. The standard layout is the same on each device and safe on each system |
