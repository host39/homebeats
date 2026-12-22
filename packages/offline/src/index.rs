use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::{fs, io};

use homebeats_contracts::{ChangesResponse, PlaylistResponse, TrackResponse};
use serde::{Deserialize, Serialize};

const FILE_NAME: &str = "library.json";

/// A playlist as the device last saw it.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredPlaylist {
    pub about: PlaylistResponse,
    pub entries: Vec<StoredEntry>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredEntry {
    pub id: String,
    pub track_id: String,
}

/// A file this device downloaded.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Copy {
    /// Below the folder, with `/` between folders.
    pub path: String,
    /// `path` before a number was added for a taken name.
    pub standard_path: String,
    pub size: u64,
    /// The server file's time.
    pub modified_at: String,
    /// The copy's own time in milliseconds, which some file systems round.
    pub saved_ms: i64,
    pub has_lyrics: bool,
    /// The track changed since its lyrics were fetched.
    pub lyrics_stale: bool,
}

/// Everything the device knows about the library, kept in one file.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Index {
    /// The server and account the rest belongs to.
    pub account: String,
    pub folder: PathBuf,
    pub cursor: Option<String>,
    pub tracks: BTreeMap<String, TrackResponse>,
    pub playlists: Vec<StoredPlaylist>,
    /// By track id.
    pub copies: BTreeMap<String, Copy>,
}

impl Index {
    /// Starts empty when the file is missing, damaged, or of another account. Copies on disk are
    /// recognized again by the next sync.
    pub fn load(state: &Path, account: &str) -> io::Result<Self> {
        let stored = match fs::read(state.join(FILE_NAME)) {
            Ok(bytes) => serde_json::from_slice(&bytes).ok(),
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(error) => return Err(error),
        };
        Ok(stored
            .filter(|index: &Self| index.account == account)
            .unwrap_or_else(|| Self {
                account: account.to_owned(),
                ..Self::default()
            }))
    }

    pub fn save(&self, state: &Path) -> io::Result<()> {
        fs::create_dir_all(state)?;
        let draft = state.join("library.json.part");
        fs::write(&draft, serde_json::to_vec(self)?)?;
        fs::rename(draft, state.join(FILE_NAME))
    }

    pub fn apply(&mut self, changes: ChangesResponse) {
        if changes.from_start {
            self.tracks.clear();
        }
        for id in changes.removed {
            self.tracks.remove(&id);
        }
        for track in changes.tracks {
            if let Some(copy) = self.copies.get_mut(&track.id) {
                copy.lyrics_stale = true;
            }
            self.tracks.insert(track.id.clone(), track);
        }
        self.cursor = Some(changes.cursor);
    }
}
