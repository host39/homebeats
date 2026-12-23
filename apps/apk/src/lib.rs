//! Homebeats for Android. The activity, the playback notification, and the places for files are
//! in `gen/android`.

use std::env;
use std::error::Error;
use std::sync::Arc;

use homebeats_device::DeviceOptions;
use tauri::{App, Manager};

/// Set by `MainActivity`, because only Android knows the paths.
const MUSIC: &str = "HOMEBEATS_MUSIC";
const DOWNLOADS: &str = "HOMEBEATS_DOWNLOADS";

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    homebeats_native::log();
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(open)
        .run(tauri::generate_context!());
    if let Err(error) = result {
        tracing::error!(error = %error, "native.app.failed");
    }
}

fn open(app: &mut App) -> Result<(), Box<dyn Error>> {
    let app = app.handle();
    let place = |name| env::var_os(name).ok_or_else(|| format!("{name} is not set"));
    let options = DeviceOptions {
        state: app.path().app_data_dir()?.join("device"),
        folder: place(MUSIC)?.into(),
        downloads: place(DOWNLOADS)?.into(),
        shown_from: None,
        keys: Arc::new(homebeats_native::SystemKeys::start()),
        origins: homebeats_native::origins(app),
        choose_folder: None,
    };
    homebeats_native::window(app, options)?.build()?;
    Ok(())
}
