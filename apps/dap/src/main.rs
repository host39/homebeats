//! Homebeats for Linux, Windows, and macOS.

// Without this, Windows opens a console beside the window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::error::Error;
use std::sync::Arc;

use homebeats_device::{ChooseFolder, DeviceOptions};
use tauri::{App, AppHandle, Manager, Wry};
use tauri_plugin_dialog::DialogExt;
use tokio::sync::oneshot;

const WIDTH: f64 = 1200.0;
const HEIGHT: f64 = 800.0;
const MIN_WIDTH: f64 = 360.0;
const MIN_HEIGHT: f64 = 480.0;

fn main() {
    homebeats_native::log();
    let result = tauri::Builder::default()
        // Two copies of the app would work on the same files.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _folder| {
            show(app);
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(open)
        .run(tauri::generate_context!());
    if let Err(error) = result {
        tracing::error!(error = %error, "native.app.failed");
        std::process::exit(1);
    }
}

fn open(app: &mut App) -> Result<(), Box<dyn Error>> {
    let app = app.handle();
    let paths = app.path();
    let music = paths.audio_dir().or_else(|_| paths.home_dir())?;
    let downloads = paths.download_dir().or_else(|_| paths.home_dir())?;
    let options = DeviceOptions {
        state: paths.app_data_dir()?.join("device"),
        folder: music.join("Homebeats"),
        downloads,
        shown_from: None,
        keys: Arc::new(homebeats_native::SystemKeys::start()),
        origins: homebeats_native::origins(app),
        choose_folder: Some(folder_dialog(app.clone())),
    };
    homebeats_native::window(app, options)?
        .title("Homebeats")
        .inner_size(WIDTH, HEIGHT)
        .min_inner_size(MIN_WIDTH, MIN_HEIGHT)
        .build()?;
    Ok(())
}

fn folder_dialog(app: AppHandle<Wry>) -> ChooseFolder {
    Arc::new(move || {
        let (chosen, choice) = oneshot::channel();
        app.dialog().file().pick_folder(move |folder| {
            let _ = chosen.send(folder);
        });
        Box::pin(async move { choice.await.ok()??.into_path().ok() })
    })
}

fn show(app: &AppHandle<Wry>) {
    let Some(window) = homebeats_native::main_window(app) else {
        return;
    };
    let shown = window
        .show()
        .and_then(|()| window.unminimize())
        .and_then(|()| window.set_focus());
    if let Err(error) = shown {
        tracing::warn!(error = %error, "native.window.show.failed");
    }
}
