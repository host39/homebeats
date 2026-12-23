# ADR-015: Native Apps

## Status

Accepted

## Context

Computers and phones should keep music for times without a connection ([#11](https://github.com/host39/homebeats/issues/11), [#12](https://github.com/host39/homebeats/issues/12), [#14](https://github.com/host39/homebeats/issues/14)), as normal files in a folder that people can open ([ADR-010](./010-offline-downloads.md)). The web app already has every screen ([ADR-014](./014-web-app.md)), and a client for each system would write them again.

## Decision

- **Tauri 2 shows the web app** in the system's web view, from a bundle inside the app. `apps/dap` is the app for Linux, Windows, and macOS, `apps/apk` the one for Android, `apps/ios` the one for iPhone and iPad, and `packages/native` is what they share.
- **The page talks to its own device only.** `packages/device` is a small HTTP server on `127.0.0.1` in the same process. It has the same routes as the API, so the screens do not know whether an answer comes from the server or from the device. An audio element also needs an address with range requests, which Tauri's commands cannot give.
- **The address is the key.** It has a new random part of 256 bits at each start, and only the app's page gets it. Another program or website cannot guess it, and the server also checks the page's origin. Tauri's own commands are all turned off.
- **The device forwards what it can and answers the rest.** With a connection, requests go to the server with the page's session, but music plays from the copy on the device when there is one. Without a connection, the reading routes answer from the copies. Changes fail with the code `OFFLINE` and are not kept for later, so they cannot conflict.
- **Copies follow the server** every 15 minutes, after each change made in the app, and when the connection returns.
- **Android gets its own playback controls.** Its web view has no Media Session API and stops with the screen, so a foreground service keeps the app running and shows the controls. The page tells it what plays through one JavaScript interface.
- **iOS plays with its web view's own controls.** The audio background mode keeps the app running while music plays. iOS closes the device's port while the app sleeps, so the port opens again under the same number when the app wakes. iOS also moves the app's files with each update, so their folder is looked up at each start.
- **The iPhone app is an unsigned `.ipa` for AltStore Classic.** AltStore signs it with the Apple Account of the person who installs it, so no developer account is needed.
- **The system keeps the key of an encrypted history** ([ADR-016](./016-play-history.md)), through a route of the device. Signing out, or choosing another server, deletes it.
- **Links leave the app.** Any other address opens in the browser.

## Consequences

### Positive

- One set of screens, and a new screen reaches every app.
- The whole device can be tested without a window (`packages/device/src/tests.rs`).

### Negative

- Each system decodes with its own web view. On Linux that is GStreamer, whose plugins the packages bring or require.
- The packages are not signed by a known publisher, so Windows and macOS warn before the first start.
- The app has to be open to sync, or on Android to play. On iOS it syncs only while it is on the screen or plays.
- iOS trusts only public certificate authorities here, because an app cannot read the certificates that a person installed.

## Alternatives Considered

| Alternative | Why rejected |
| --- | --- |
| Tauri commands and a custom protocol | A second way to every route, and media over custom protocols does not seek on every system |
| Opening the server's own page in the window | Nothing opens without a connection |
| A service worker in the browser | The copies are not files that people can open, and browsers delete them |
