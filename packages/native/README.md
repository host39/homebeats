# Homebeats: Native

What the Tauri apps share: the window, its access to [`packages/device`](../device), links that open in the browser, and the system's secret store. The design is in [ADR-015](../../docs/adr/015-native-apps.md).

This folder is also the root of the apps' own Cargo workspace. They need the web view's system libraries, which the API does not, so `cargo` in the repository's root never builds them. `make native-check` does.

## Secret Store

`src/keys.rs` keeps the key of an encrypted history ([ADR-016](../../docs/adr/016-play-history.md)): in the Secret Service on Linux, the Keychain on macOS and iOS, the Credential Manager on Windows, and the Keystore on Android. Its test needs the real store, so it only runs when asked. On Linux without a desktop session:

```bash
dbus-run-session -- bash -c 'echo -n test | gnome-keyring-daemon --unlock --components=secrets &&
  cargo test --manifest-path packages/native/Cargo.toml -p homebeats-native -- --ignored'
```
