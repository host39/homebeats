//! The API a native app's page talks to, on the app's own device.
//!
//! It passes requests on to the chosen server, plays the device's copies, and answers from them
//! while the server is out of reach. The page sees one server that is always there. See
//! `docs/adr/015-native-apps.md`.

mod address;
mod catalog;
mod device;
mod keys;
mod loopback;
mod offline;
mod proxy;
mod routes;
mod saving;
mod settings;
#[cfg(test)]
mod testing;
#[cfg(test)]
mod tests;
mod tls;

use std::future::Future;
use std::io;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;

use tokio::sync::Notify;

use crate::device::Device;
use crate::loopback::Loopback;

pub use crate::keys::KeyStore;

/// Asks the person for a folder. `None` when they changed their mind.
pub type ChooseFolder =
    Arc<dyn Fn() -> Pin<Box<dyn Future<Output = Option<PathBuf>> + Send>> + Send + Sync>;

pub struct DeviceOptions {
    /// Keeps the settings and the index of the library.
    pub state: PathBuf,
    /// Where the music goes until the person chooses another folder.
    pub folder: PathBuf,
    /// Where files go that the person saves for other programs.
    pub downloads: PathBuf,
    /// The secret store of the system.
    pub keys: Arc<dyn KeyStore>,
    /// Origins of the app's page, as `tauri://localhost`.
    pub origins: Vec<String>,
    /// The folder that people see as the app's own. Its files are shown without the way to it.
    pub shown_from: Option<PathBuf>,
    /// `None` where the app has only one place for files.
    pub choose_folder: Option<ChooseFolder>,
}

#[derive(Debug, thiserror::Error)]
pub enum StartError {
    #[error("the device's files could not be read: {0}")]
    Storage(#[from] io::Error),
    #[error("the encrypted connection could not be set up: {0}")]
    Tls(#[from] rustls::Error),
    #[error("the client could not be built: {0}")]
    Client(#[from] reqwest::Error),
    #[error("the system gave no random numbers: {0}")]
    Random(getrandom::Error),
}

pub struct Running {
    /// The base address for the page.
    pub address: String,
    listen_again: Arc<Notify>,
}

impl Running {
    /// For systems that close the port of a sleeping app, once it is awake.
    pub fn listen_again(&self) {
        self.listen_again.notify_one();
    }
}

/// Starts to answer on this machine only. Must run inside a Tokio runtime.
///
/// Other programs on the device can reach the port too, so the address holds a secret.
pub async fn start(options: DeviceOptions) -> Result<Running, StartError> {
    let (origins, downloads) = (options.origins.clone(), options.downloads.clone());
    let device = Arc::new(Device::open(options, tls::client()?)?);
    let mut secret = [0; 32];
    getrandom::fill(&mut secret).map_err(StartError::Random)?;
    let secret: String = secret.iter().map(|byte| format!("{byte:02x}")).collect();

    let listen_again = Arc::new(Notify::new());
    let listener = Loopback::open(listen_again.clone()).await?;
    let address = format!("http://{}/{secret}", listener.address());
    let router = routes::router(device.clone(), &secret, origins, downloads);
    tokio::spawn(async move {
        if let Err(error) = axum::serve(listener, router).await {
            tracing::error!(error = %error, "device.server.stopped");
        }
    });
    tokio::spawn(async move { device.keep_synced().await });
    Ok(Running {
        address,
        listen_again,
    })
}
