use std::path::PathBuf;

use homebeats_contracts::{Downloads, Selection, TrackResponse};
use homebeats_core::fold;
use serde::{Deserialize, Serialize};

use crate::index::StoredPlaylist;

/// What one device keeps, chosen on that device.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OfflineSettings {
    pub downloads: Downloads,
    /// Where the copies go. The app suggests the system's music folder.
    pub folder: PathBuf,
}

impl OfflineSettings {
    pub fn include(&self, track: &TrackResponse, playlists: &[StoredPlaylist]) -> bool {
        match &self.downloads {
            Downloads::Everything => true,
            Downloads::Nothing => false,
            Downloads::Selected(selection) => selected(selection, track, playlists),
        }
    }
}

fn selected(selection: &Selection, track: &TrackResponse, playlists: &[StoredPlaylist]) -> bool {
    selection.tracks.contains(&track.id)
        || selection.albums.contains(&track.album_id)
        || selection.artists.iter().any(|artist| {
            let artist = fold(artist);
            artist == fold(&track.artist) || artist == fold(&track.album_artist)
        })
        || playlists.iter().any(|playlist| {
            let entries = &playlist.entries;
            selection.playlists.contains(&playlist.about.id)
                && entries.iter().any(|entry| entry.track_id == track.id)
        })
}
