# Homebeats Architecture

## Library and Service

The server serves the web application and indexes originals in an operator-selected music directory. Its disk scanner reconciles additions, moves and temporary disappearances. Keep local artwork, lyrics and tags alongside the audio. Stable recording identity and revisions preserve playlist entries and synchronize catalog edits even when files move. Keep profiles, playlists and related state in PostgreSQL separate from the music directory.

The API mediates uploads, streaming, metadata writes and account access. Check duplicate files and conflicting destinations, stage writes and preserve unchanged audio. Media tickets authorize a narrow read for clients that cannot attach the normal header. Their access must end with the granting credential. Share links expose live selected sets with their own expiration and revocation. A Subsonic facade maps compatible calls to the same storage and authority. The isolated optional import helper queues work and leaves already imported tracks intact on cancellation.

## Clients and History

Native desktop and Android shells reuse the web player and maintain selected downloads through a device/offline layer. Prefer existing managed files, keep partial copies invisible and distinguish application cache from files saved by the user. The web shell can reopen but its audio typically needs the service. RSAuth supplies account access and vault primitives. History begins locally. Explicit sync seals fixed-size chapters on devices and reconciles revisions. The server retains only sealed chapters. Player passwords and assistant tools do not grant account history access.

## Verification

Run the same upload, playlist, metadata and access cases across browser, native and compatible Subsonic clients. Exercise defunct tickets, paused imports, missing storage, offline corrections, stale history versions and restored scan generations. Back up originals, relational state and the operator settings needed to start the same installation.

See [Features](FEATURE.md) for precise behavior and [the companion document](IDEA.md) for its context.
