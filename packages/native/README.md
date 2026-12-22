# Homebeats: Native

What the Tauri apps share: the window, its access to [`packages/device`](../device), and links that open in the browser. The design is in [ADR-015](../../docs/adr/015-native-apps.md).

This folder is also the root of the apps' own Cargo workspace. They need the web view's system libraries, which the API does not, so `cargo` in the repository's root never builds them. `make native-check` does.
