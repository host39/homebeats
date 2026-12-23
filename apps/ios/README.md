# Homebeats: iOS

The app for iPhone and iPad with iOS 16.4 or later: the web app in a web view, with music kept on the device ([ADR-015](../../docs/adr/015-native-apps.md)). It asks for the address of a Homebeats server at the first start.

| What | Where |
| --- | --- |
| Music | `Homebeats/Music` in the Files app, under On My iPhone. iOS deletes it with the app, and backups leave it out |
| Saved songs | `Homebeats/Downloads` in the Files app |
| Playback in the background | The `audio` background mode in `Info.ios.plist`. The web view shows the song on the lock screen and follows headsets |
| Apple's frameworks | `src/system.rs`: the audio session, and what backups leave out |

## Install

The app is distributed through [AltStore Classic](https://faq.altstore.io/altstore-classic/your-altstore) only, which signs it with the Apple Account of the person who installs it. There is no App Store or TestFlight build.

1. Set up AltStore Classic on the iPhone with AltServer on a computer.
2. Get `Homebeats.ipa`: the `homebeats-iOS` artifact of a run of the [Native apps workflow](../../.github/workflows/native.yml) (signed in to GitHub, and unzipped).
3. In AltStore, open My Apps, tap +, and choose the file.

A free Apple Account can have three such apps active at once, AltStore included, and each stops opening after 7 days. AltStore refreshes them while the iPhone can reach AltServer. Installing a newer `.ipa` over the app keeps its music; deleting the app deletes it.

A server at home makes iOS ask for access to the local network. Without it the app cannot reach that server.

## Limits

- Songs download only while the app is on the screen or plays.
- The app accepts `https` only with a certificate from a public authority. A server at home also works with `http`, for example over Tailscale.
- The volume follows the buttons of the device. iOS may stop music in the background while the equalizer or the volume boost is on.

## Build

`make ipa` builds the unsigned `gen/apple/build/arm64/Homebeats.ipa`. It needs a Mac with Xcode, and no Apple developer account. The first run writes the Xcode project to `gen/apple`, which is not committed.

## Test

`node apps/ios/test/simulator.mjs <Homebeats.app>` starts a debug build in an iPhone simulator and plays music from a small server on the computer: without that server, in the background, and after the app comes back. The workflow runs it on `main` and on demand, only while the Actions variable `IOS_BUILDS` is `true`.
