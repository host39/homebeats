# Homebeats: Android

The app for phones and tablets with Android 8 or later: the web app in a web view, with music kept on the phone ([ADR-015](../../docs/adr/015-native-apps.md)). It asks for the address of a Homebeats server at the first start.

| What | Where |
| --- | --- |
| Music | `Android/media/com.host39.homebeats` in the phone's storage. File managers and other players see it, and no permission is needed. Android deletes it with the app |
| Saved songs | The Downloads folder. On Android 10 and older, `Android/media/Downloads` |
| Playback in the background | `PlaybackService.kt`: the notification, the lock screen, headsets, and media keys |
| Log | `adb logcat -s RustStdoutStderr` |

## Build

`make apk` needs the Android SDK, the NDK in `NDK_HOME`, Java 21, and the Rust target `aarch64-linux-android`. It writes a debug APK into `gen/android/app/build/outputs/apk`.

The [Native apps workflow](../../.github/workflows/native.yml) builds a release APK for phones and keeps it for 14 days. It is signed with a debug key, which changes with every build: Android asks to remove the app before another build can be installed.

## Test

`node apps/apk/test/emulator.mjs <debug APK>` installs the app on a running emulator and plays music from a small server on the computer: in the background, with the screen off, with media keys, and without the server. The workflow runs it.
