# ADR-012: Imports From Websites

## Status

Accepted

## Context

Some of the music people may copy, such as their own recordings, concerts, and freely licensed releases, is on websites. Bringing it in by hand takes several programs. Homebeats is not a supplier of music, and it should not depend on how a website works today.

## Decision

Homebeats runs [yt-dlp](https://github.com/yt-dlp/yt-dlp), which knows more than a thousand sites and is kept up to date by its community.

- **Off until the operator sets it up**: `IMPORT_PROGRAM` names the installed program. The container image does not contain it. It changes often, needs Python and FFmpeg, and is the operator's choice.
- **A job with an answer for each item**: an import runs in the background, one at a time. It lists every track as added, already there, or failed with the reason in plain words. Tracks appear in the library as they arrive, and a canceled import keeps the ones it has.
- **Ordinary uploads**: a fetched file goes through the same service as an upload, so formats, tags, names, sizes, and rights follow the same rules ([ADR-006](./006-music-library.md)).
- **No re-encoding**: the site's own audio is kept in its format, with the title, artist, and cover the site gives.
- **Only known sites**: yt-dlp's generic mode is off. It would fetch any address, also ones inside the operator's network. The program sees none of the server's settings or secrets.

Imports are not sharing. Sending music to a person is a separate feature.

## Consequences

### Positive

- New and changed websites need an update of yt-dlp and nothing from Homebeats.
- Servers without the program have no import code to reach.

### Negative

- Tags are as good as the site's. They can be corrected afterwards ([ADR-008](./008-tags-artwork-and-lookups.md)).
- The list of imports is gone after a restart. The tracks are not.
- People are responsible for having the right to copy what they import.

## Alternatives Considered

| Alternative | Why rejected |
| --- | --- |
| yt-dlp inside the image | Adds Python and FFmpeg for everyone, and is out of date within weeks |
| Own code for a few sites | Breaks whenever a site changes |
| cobalt, gallery-dl, and similar tools | Know fewer sites with music, or need a service of their own |
