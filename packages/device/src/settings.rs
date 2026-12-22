use std::path::{Path, PathBuf};
use std::{fs, io};

use homebeats_contracts::Downloads;
use serde::{Deserialize, Serialize};
use serde_json::Value;

const FILE_NAME: &str = "device.json";

/// What the device remembers between starts. The session stays with the page.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub server: Option<String>,
    pub downloads: Downloads,
    pub folder: PathBuf,
    /// The server's last answer about the signed-in person, for starts without a connection.
    pub me: Option<Value>,
}

impl Settings {
    /// Starts over when the file is missing or damaged.
    pub fn load(state: &Path, folder: PathBuf) -> io::Result<Self> {
        let stored = match fs::read(state.join(FILE_NAME)) {
            Ok(bytes) => serde_json::from_slice(&bytes).ok(),
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(error) => return Err(error),
        };
        Ok(stored.unwrap_or(Self {
            server: None,
            downloads: Downloads::default(),
            folder,
            me: None,
        }))
    }

    pub fn save(&self, state: &Path) -> io::Result<()> {
        fs::create_dir_all(state)?;
        let draft = state.join("device.json.part");
        fs::write(&draft, serde_json::to_vec(self)?)?;
        fs::rename(draft, state.join(FILE_NAME))
    }

    /// Names the server and the person.
    pub fn account(&self) -> Option<String> {
        let id = self.me.as_ref()?["data"]["id"].as_str()?;
        Some(format!("{} {id}", self.server.as_ref()?))
    }
}
