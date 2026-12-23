//! Homebeats for iPhone and iPad. `Info.ios.plist` allows the music in the background and shows the
//! app's folder in the Files app.

#[cfg(target_os = "ios")]
mod system;

use std::error::Error;
use std::fs;
use std::sync::Arc;

use homebeats_device::DeviceOptions;
use tauri::{App, Manager, Window, WindowEvent};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    homebeats_native::log();
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(open)
        .on_window_event(wake)
        .run(tauri::generate_context!());
    if let Err(error) = result {
        tracing::error!(error = %error, "native.app.failed");
    }
}

fn open(app: &mut App) -> Result<(), Box<dyn Error>> {
    let app = app.handle();
    let documents = app.path().document_dir()?;
    let music = documents.join("Music");
    fs::create_dir_all(&music)?;
    #[cfg(target_os = "ios")]
    {
        system::leave_out_of_backups(&music);
        system::play_in_background();
    }
    let options = DeviceOptions {
        state: app.path().app_data_dir()?.join("device"),
        folder: music,
        downloads: documents.join("Downloads"),
        shown_from: Some(documents),
        keys: Arc::new(homebeats_native::SystemKeys::start()),
        origins: homebeats_native::origins(app),
        choose_folder: None,
    };
    let window = homebeats_native::window(app, options)?;
    #[cfg(debug_assertions)]
    let window = match std::env::var("HOMEBEATS_TEST_SCRIPT") {
        Ok(script) => window.initialization_script(script),
        Err(_) => window,
    };
    window.build()?;
    Ok(())
}

/// iOS takes the port from an app that sleeps.
fn wake(window: &Window, event: &WindowEvent) {
    #[cfg(mobile)]
    if let WindowEvent::Resumed = event {
        homebeats_native::listen_again(window.app_handle());
    }
    #[cfg(not(mobile))]
    let _ = (window, event);
}
