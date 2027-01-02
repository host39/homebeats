# Homebeats Features

A household hosts its own music files. All signed-in accounts share the playable catalog and its metadata. Each owns private playlists, device preferences, shares and listening history. A link recipient is restricted to the linked collection. The service supplies no music subscription or licensing catalog.

Supported describes behavior present in the reviewed revision. Required identifies approved work that remains. Open questions are outside those commitments.

## Feature Index

| ID | Area | Outcome | Status |
| --- | --- | --- | --- |
| [F-001](#f-001-join-a-particular-library) | Accounts and operations | Join a particular library | Supported |
| [F-002](#f-002-complete-account-transitions) | Accounts and operations | Complete account transitions | Required |
| [F-003](#f-003-scan-the-disk-library) | Accounts and operations | Scan the disk library | Supported |
| [F-004](#f-004-operate-and-restore) | Accounts and operations | Operate and restore | Supported |
| [F-005](#f-005-browse-and-search) | Catalog and playback | Browse and search | Supported |
| [F-006](#f-006-upload-and-remove-music) | Catalog and playback | Upload and remove music | Supported |
| [F-007](#f-007-stream-original-audio) | Catalog and playback | Stream original audio | Supported |
| [F-008](#f-008-control-a-playing-queue) | Catalog and playback | Control a playing queue | Supported |
| [F-009](#f-009-adjust-the-listening-experience) | Catalog and playback | Adjust the listening experience | Supported |
| [F-010](#f-010-maintain-ordered-private-playlists) | Playlists and metadata | Maintain ordered private playlists | Supported |
| [F-011](#f-011-move-lists-between-players) | Playlists and metadata | Move lists between players | Supported |
| [F-012](#f-012-read-and-maintain-lyrics) | Playlists and metadata | Read and maintain lyrics | Supported |
| [F-013](#f-013-edit-recording-metadata) | Playlists and metadata | Edit recording metadata | Supported |
| [F-014](#f-014-find-tags-and-covers) | Playlists and metadata | Find tags and covers | Supported |
| [F-015](#f-015-choose-native-downloads) | Offline and history | Choose native downloads | Supported |
| [F-016](#f-016-refresh-managed-copies) | Offline and history | Refresh managed copies | Supported |
| [F-017](#f-017-measure-listening-privately) | Offline and history | Measure listening privately | Supported |
| [F-018](#f-018-synchronize-encrypted-history) | Offline and history | Synchronize encrypted history | Supported |
| [F-019](#f-019-import-from-supported-sites) | Connections and distribution | Import from supported sites | Supported |
| [F-020](#f-020-share-a-live-selection) | Connections and distribution | Share a live selection | Supported |
| [F-021](#f-021-use-subsonic-players) | Connections and distribution | Use Subsonic players | Supported |
| [F-022](#f-022-delegate-to-assistants) | Connections and distribution | Delegate to assistants | Supported |
| [F-023](#f-023-constrain-delegated-and-shared-resources) | Connections and distribution | Constrain delegated and shared resources | Required |

## Accounts and operations

### F-001 Join a particular library

**Supported.** Set up the first administrator through RSAuth. Users sign in to the selected server, including a second step when required. Configured registration can require approval. Administrators manage accounts and roles. Use configured recovery when available. Keep known devices per person. End a session on a mismatched account response.

**Acceptance.** A login created for one server cannot open another. Signing out does not erase recognition of that device.

### F-002 Complete account transitions

**Required.** Carry a pending sign-in secret migration through two-factor verification. Only complete the transition after the second step succeeds. A second factor must not strand existing users when the operator rotates the setup.

**Acceptance.** After rotation an enrolled person signs in, completes the challenge and can sign in again under the new setup.

### F-003 Scan the disk library

**Supported.** Scan the configured music directory on startup, every fifteen minutes by default (zero disables periodic scans) and on a manager or administrator request. Ignore hidden files and links, reuse unchanged size and modification time, and match moved tracks by content fingerprint. Hide missing tracks. Stop an unexpectedly empty scan with MUSIC_FOLDER_EMPTY to preserve a disconnected collection.

**Acceptance.** Moving a file preserves playlist identity. Reconnecting a temporarily missing album restores it to its old positions without new uploads.

### F-004 Operate and restore

**Supported.** Preserve usable audio, tags, covers and lyrics on disk. Back up those originals and the database for accounts, playlists and sealed records, together with necessary server configuration. Apply pending migrations on startup by default. A rebuilt index can be rescanned. A changed sync generation forces fresh enumeration.

**Acceptance.** Restoring a different index invalidates a device cursor. The device refreshes instead of skipping tracks based on the old sequence.

## Catalog and playback

### F-005 Browse and search

**Supported.** Browse songs, artists, albums, folders and recent additions. Search by text and open a result to play or inspect its album, artist and metadata. Display track and disc numbers, title, artist, album, genre, year, format and duration where available.

**Acceptance.** A new track appears in its folder and recent additions. A missing file disappears from playable results.

### F-006 Upload and remove music

**Supported.** Allow eight concurrent uploads with a default file limit of 1024 MB. Accept one original per upload for any signed-in listener. Read tags and organize by album artist, album and numbered title. Reuse an identical destination, number a different collision and report failures individually. Users can delete their uploads. Managers and administrators can delete any. Deletion removes playlist entries. Removing an account clears attribution.

**Acceptance.** Two different recordings sharing a name remain separate. A listener may stream another person's upload without permission to remove it.

### F-007 Stream original audio

**Supported.** Play original formats without transcoding. Issue media-only tickets for clients unable to send normal authorization. Cap at twelve hours and check the issuing session or token each time. Support position changes. A missing decoder requires a compatible client.

**Acceptance.** A previously working media address stops granting new reads after sign-out. It cannot edit the library.

### F-008 Control a playing queue

**Supported.** Start an item, pause, resume, seek, move backward or forward, inspect and reorder the queue, shuffle and repeat. Shuffle All draws up to 500 random songs. Preload the next item about twenty seconds from the end. Remember queue and position locally.

**Acceptance.** Reopen the player on the same device and resume its queue. Changing one player's order leaves other devices' queues alone.

### F-009 Adjust the listening experience

**Supported.** Offer volume, boost, a five-band equalizer, appearance settings and artwork-based styling. Remember local preferences. Show current artwork and synchronized text where available. Keep playback available across views.

**Acceptance.** Change equalization and move to search. The playing track continues with the adjustment and the stored original is unchanged.

## Playlists and metadata

### F-010 Maintain ordered private playlists

**Supported.** Create, rename and delete named playlists. Add, remove and reorder entry instances online. Preserve independent edits and fetch changed revisions on refresh. Even managers cannot inspect other accounts' private lists. Favourites is the playlist of that name.

**Acceptance.** Remove one of two occurrences and keep the other. Rename Favourites and marking a new favourite starts a new set.

### F-011 Move lists between players

**Supported.** Export UTF-8 extended M3U paths relative to the library. On import accept foreign paths, compare suffixes case-insensitively and prefer the longest unambiguous match. Do not guess between equal matches.

**Acceptance.** A Windows path can match a moved library on Linux. A filename shared by two albums needs more path context.

### F-012 Read and maintain lyrics

**Supported.** Prefer a matching .lrc beside the recording, falling back to embedded lyrics. Accept plain text and timed lines, following playback time for synchronized lyrics. Offer suggestions via LRCLIB and require selection before saving.

**Acceptance.** Seeking changes the highlighted line. A plain lyric stays readable and declining a suggestion leaves it untouched.

### F-013 Edit recording metadata

**Supported.** Edit permitted tracks individually or apply one patch to 1–100 tracks. Omitted fields survive, null clears. Check rights for the whole selection before writes. Verify each rewritten copy before replacement and update all tag variants without moving files. Report disk failures per track. In sequential client work retry failed items or stop remaining work by leaving.

**Acceptance.** One unauthorized selection changes nothing. A later disk failure leaves the affected original readable and already successful edits intact.

### F-014 Find tags and covers

**Supported.** Use MusicBrainz and Cover Art Archive as optional suggestions. Lookups can disclose search metadata externally. Save accepted album art inside the album's files. Prefer embedded art then cover, folder or front JPEG or PNG files.

**Acceptance.** A failed lookup leaves manual editing available. An album with no embedded image can still display its folder cover.

## Offline and history

### F-015 Choose native downloads

**Supported.** Linux, Windows, macOS and Android clients offer the whole library by default, selected artists, albums, playlists and tracks, or streaming only. Store originals and neighboring LRC files in an adjustable folder. Move copies when changing it. Android 8+ supports screen-off playback, headset keys, lock screen and notification controls. Android/media/com.host39.homebeats is visible to other players and is removed on uninstall. Save Song writes separately to Downloads (Android/media/Downloads through Android 10). Desktop build targets do not guarantee published Windows or macOS packages. Web playback streams even with the installed shell.

**Acceptance.** Download a playlist, disconnect and open its tracks in another compatible player. Browser installation alone does not download music.

### F-016 Refresh managed copies

**Supported.** Sync about every fifteen minutes, after local changes and on reconnection. Prefer local copies even online. Read from copies while disconnected. Reject changes as OFFLINE without queuing them. Stop on a missing drive and never publish partial copies. Apply additions, revisions and removals. Replace or remove only unchanged copies created by this app. Number competing names and keep unrelated or user-modified files.

**Acceptance.** Remove a track remotely while a local copy has been edited. The next refresh preserves the edited file.

### F-017 Measure listening privately

**Supported.** Count actual listening at half the recording or four minutes, whichever comes first. Seeking ahead adds no time. Record track identity, title, artist, start and duration heard. Compute recent, most played and On This Day locally. By default history stays on that device.

**Acceptance.** Skip to the last seconds without credit. Listen four minutes to a long recording and see one play with additional listening reflected at the end.

### F-018 Synchronize encrypted history

**Supported.** Opt in to sharing sealed history across devices. Use a recovery key and selected unlock methods such as password, passphrase or security key. Disabling sync moves history locally, removes remote chapters and ends the vault last. Other devices require confirmation. Resume interrupted chapter re-encryption from an unlocked device after key replacement. Local-only history and unsent plays can survive logout in the browser profile. Browser unlock lasts in memory. Group roughly 300 plays per fixed-size chapter. Sync every fifteen minutes, on opening history and before sign-out. Reject stale versions, invalid key references and excess storage.

**Acceptance.** Reloading a browser requires unlocking again. A conflicting upload cannot silently replace newer history. A server reader cannot see the listening timeline.

## Connections and distribution

### F-019 Import from supported sites

**Supported.** Only enable when the operator supplies an import program. Process one background job at a time from recognized providers without generic fetching. Preserve original audio and supplied metadata through ordinary upload rules. Report added, duplicate or failed per item. Cancellation preserves completed additions. Restart loses job records.

**Acceptance.** Stop a three-track job after the first addition. The first is playable immediately. A server without the program offers no import.

### F-020 Share a live selection

**Supported.** Create a link for one track, album or owned playlist lasting 1–30 days. Downloads of originals default off. Anyone with the link can play only that selection. List, copy again or revoke owned links. Follow live membership. Stop access on expiry, owner disablement or target deletion. Download restrictions cannot prevent recording.

**Acceptance.** A later playlist addition appears on the guest page. Disabling downloads refuses the download operation. Revoking the link ends subsequent access.

### F-021 Use Subsonic players

**Supported.** From a session generate a username and a once-shown password. An OpenSubsonic API key client may use a personal access token instead. Provide dedicated player credentials with revocation and password-change invalidation. Support server and own-user information, permitted scans, directory and tag browsing, genres, album lists, random and genre songs, search including empty queries, playlist management, original streaming and downloads, artwork and lyrics. Accept scrobbles without adding history. Protocol favourites, similar and top songs, bookmarks, podcasts and radio supply no content.

**Acceptance.** A compatible player opens Favourites as a playlist. A scrobble never creates readable server history.

### F-022 Delegate to assistants

**Supported.** Issue a bearer token from Settings for streamable HTTP MCP. Default to read-only. Offer overview, genres, track and album search with text, years, genre and random ordering, pages up to 200 tracks, private playlists and lyric and tag suggestions. Require write permission and underlying rights to change playlists, save lyrics or edit tags. Omit history and filesystem paths.

**Acceptance.** A read-only assistant can suggest a one-hour selection but needs explicit write authority to create the synchronized playlist.

### F-023 Constrain delegated and shared resources

**Required.** Ensure a token cannot mint share access beyond its authority. Bound competing uploads and searches for fair access, isolate imports from private services and restrict database reads to dedicated privileges. Preserve other accounts' ability to browse during heavy work.

**Acceptance.** After delegated authority ends, a link it created must no longer grant unintended access. Another user can still upload and browse during large batches and searches. An import cannot reach internal-only resources. A read-only database identity cannot modify a record.

## Open Questions

The choice to allow a service-readable history remains owner-gated. Current shared history is device-readable only. Public collaborative lists, release readiness on every platform, external provider behavior and full device recovery need separate confirmation.
