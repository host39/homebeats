# Homebeats: Desktop

The app for Linux, Windows, and macOS: the web app in a window, with music kept in a folder on the computer ([ADR-015](../../docs/adr/015-native-apps.md)). It asks for the address of a Homebeats server at the first start.

| What | Where |
| --- | --- |
| Music | `Homebeats` in the music folder. Settings, On This Device chooses another folder and what to keep |
| Settings and index | The app's data folder (`com.host39.homebeats`) |
| Log | Standard error, filtered by `RUST_LOG` |

## Build

Install the [system libraries for Tauri](https://v2.tauri.app/start/prerequisites/). On Linux the GStreamer plugins `good` and `libav` play the music.

| Command | What it does |
| --- | --- |
| `make dev-desktop` | Runs the app with the web dev server, which `pnpm --filter @homebeats/web dev` starts |
| `make desktop` | Builds the packages for this system into `packages/native/target/release/bundle` |
| `make native-check` | Formatting, Clippy, and tests |

The [Desktop apps workflow](../../.github/workflows/native.yml) builds the `.deb`, AppImage, `.dmg`, and Windows installer, starts each app once, and keeps the packages for 14 days. They are not signed by a known publisher, so macOS and Windows ask before the first start.

The macOS and Windows jobs are switched off until shortly before the first release, so for now the workflow makes only the Linux packages. The repository variables `ENABLE_EXE` (Windows) and `ENABLE_DMG` (macOS, Apple silicon and Intel) turn them on with the value `true`. Until then, `make desktop` builds the package on such a computer.
