# ADR-014: Web App

## Status

Accepted

## Context

People need a compact client for the whole library in any browser, on a phone as well as on a large screen ([#10](https://github.com/host39/homebeats/issues/10), [#15](https://github.com/host39/homebeats/issues/15), [#17](https://github.com/host39/homebeats/issues/17)).

## Decision

- **The server serves the app.** `WEB_DIR` points at the built bundle, and the image has it. One address needs no CORS and no second host. Unknown paths outside `/api`, `/health`, `/mcp`, and `/rest` answer `index.html`. The content security policy allows only the server itself; `wasm-unsafe-eval` is there for the OPAQUE sign-in and the key vault ([ADR-016](./016-play-history.md)).
- **The player lives outside React** (`apps/web/src/player`): two audio elements, the queues, and the equalizer. Screens read it through `usePlayer`.
- **Gapless playback uses the second element.** It loads the next song 20 seconds before the end and starts when the first one is over. Songs are streamed and not decoded as a whole, so the start is right to about 10 ms, not to the sample.
- **Playback state stays on the device**: queues, position, volume, equalizer, and the look of the app are in `localStorage`. Queues and position go away when the person signs out.
- **Favourites are a playlist** with the name "Favourites". They sync, export, and show in Subsonic players like any other playlist, without an API of their own.
- **Many songs change one after another.** Each song has its own result, a failed one can be tried again, and leaving the screen stops the rest.
- **The app only streams.** Offline music belongs to the native apps ([ADR-010](./010-offline-downloads.md)).
- **No fonts from the web.** Inter and Noto Serif are part of the build (`@fontsource`), so nothing asks another server for them.

## Consequences

### Positive

- The web app and the server have the same version in an image.
- A person starts with one address and nothing else to install.

### Negative

- Renaming the "Favourites" playlist starts a new, empty set of favourites.
- "Shuffle All" takes 500 random songs, as many as one request gives.
