use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use homebeats_contracts::TrackResponse;

use crate::KeyStore;

/// A track in the server's folder `music/<album>`. The artist's id is `artist-<name>`.
pub fn track(id: &str, title: &str, artist: &str, album: &str) -> TrackResponse {
    TrackResponse {
        id: id.to_owned(),
        album_id: format!("album-{album}"),
        artist_id: format!("artist-{artist}"),
        title: title.to_owned(),
        artist: artist.to_owned(),
        album: album.to_owned(),
        album_artist: artist.to_owned(),
        genre: None,
        year: None,
        track_number: None,
        disc_number: None,
        duration_ms: 1000,
        content_type: "audio/wav".to_owned(),
        bitrate_kbps: None,
        sample_rate: None,
        channels: None,
        bit_depth: None,
        size: 0,
        path: format!("music/{album}/{title}.wav"),
        added_at: "2026-01-01T00:00:00Z".to_owned(),
        modified_at: "2026-01-01T00:00:00Z".to_owned(),
        changeable: true,
    }
}

/// Lasts as long as the test, so that it can start the device twice.
#[derive(Default)]
pub struct MemoryKeys(Mutex<HashMap<String, String>>);

impl MemoryKeys {
    fn keys(&self) -> MutexGuard<'_, HashMap<String, String>> {
        self.0.lock().expect("not poisoned")
    }
}

impl KeyStore for MemoryKeys {
    fn read(&self, account: &str) -> Option<String> {
        self.keys().get(account).cloned()
    }

    fn write(&self, account: &str, key: &str) {
        self.keys().insert(account.to_owned(), key.to_owned());
    }

    fn delete(&self, account: &str) {
        self.keys().remove(account);
    }
}
