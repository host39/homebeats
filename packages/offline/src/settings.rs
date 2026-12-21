use std::path::PathBuf;

use homebeats_contracts::TrackResponse;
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

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum Downloads {
    #[default]
    Everything,
    Selected(Selection),
    /// Only stream. Copies made earlier are deleted.
    Nothing,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Selection {
    /// Names, because an artist's tracks and albums carry only the name.
    pub artists: Vec<String>,
    /// Ids, as the rest.
    pub albums: Vec<String>,
    pub playlists: Vec<String>,
    pub tracks: Vec<String>,
}

impl Downloads {
    pub fn include(&self, track: &TrackResponse, playlists: &[StoredPlaylist]) -> bool {
        match self {
            Self::Everything => true,
            Self::Nothing => false,
            Self::Selected(selection) => selection.include(track, playlists),
        }
    }
}

impl Selection {
    fn include(&self, track: &TrackResponse, playlists: &[StoredPlaylist]) -> bool {
        self.tracks.contains(&track.id)
            || self.albums.contains(&track.album_id)
            || self.artists.iter().any(|artist| {
                let artist = fold(artist);
                artist == fold(&track.artist) || artist == fold(&track.album_artist)
            })
            || playlists.iter().any(|playlist| {
                self.playlists.contains(&playlist.id) && playlist.track_ids.contains(&track.id)
            })
    }
}
