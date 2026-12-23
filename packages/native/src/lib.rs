//! What the Tauri apps share. Each app is one window with the web app in it, which talks to
//! `homebeats-device` in the same process and to nothing else. See `docs/adr/015-native-apps.md`.

mod keys;
mod navigation;

use homebeats_device::{DeviceOptions, Running};
use tauri::{AppHandle, Manager, Runtime, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use tracing_subscriber::EnvFilter;

pub const MAIN: &str = "main";

pub use crate::keys::SystemKeys;

/// Logs to stderr, filtered by `RUST_LOG`.
pub fn log() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into());
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(filter)
        .init();
}

/// Where the page comes from, as its requests say.
pub fn origins<R: Runtime>(app: &AppHandle<R>) -> Vec<String> {
    let bundle = if cfg!(any(windows, target_os = "android")) {
        "http://tauri.localhost"
    } else {
        "tauri://localhost"
    };
    let mut origins = vec![bundle.to_owned()];
    if tauri::is_dev()
        && let Some(server) = &app.config().build.dev_url
    {
        origins.push(server.origin().ascii_serialization());
    }
    origins
}

/// Starts the device's API and prepares the window, whose page finds the address in
/// `window.homebeatsDevice` (`apps/web/src/config.ts`).
pub fn window<R: Runtime>(
    app: &AppHandle<R>,
    options: DeviceOptions,
) -> Result<WebviewWindowBuilder<'_, R, AppHandle<R>>, Box<dyn std::error::Error>> {
    let device = tauri::async_runtime::block_on(homebeats_device::start(options))?;
    let script = format!("window.homebeatsDevice = '{}';", device.address);
    app.manage(device);
    let opener = app.clone();
    let window = WebviewWindowBuilder::new(app, MAIN, WebviewUrl::default())
        .initialization_script(script)
        .on_navigation(move |url| navigation::decide(&opener, url));
    Ok(window)
}

/// Opens the port of the device's API again, for systems that close it while the app sleeps.
pub fn listen_again<R: Runtime>(app: &AppHandle<R>) {
    if let Some(device) = app.try_state::<Running>() {
        device.listen_again();
    }
}

pub fn main_window<R: Runtime>(app: &AppHandle<R>) -> Option<WebviewWindow<R>> {
    app.get_webview_window(MAIN)
}
