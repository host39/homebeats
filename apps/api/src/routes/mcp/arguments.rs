//! What the tools take. The descriptions are written for the assistant.

use rmcp::schemars::{self, JsonSchema};
use serde::Deserialize;

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum FindOrder {
    /// By artist, album, and track number.
    #[default]
    Album,
    Title,
    /// Newest in the library first.
    Added,
    /// A different sample on every call.
    Random,
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct FindTracks {
    /// Words from the title, artist, or album. All must match. Case and accents do not matter.
    pub query: Option<String>,
    /// A genre exactly as library_overview lists it. Case does not matter.
    pub genre: Option<String>,
    pub album_id: Option<String>,
    /// First year of release to include.
    pub year_from: Option<u16>,
    /// Last year of release to include.
    pub year_to: Option<u16>,
    pub order: FindOrder,
    /// 1 to 200 tracks, 50 when left out.
    pub limit: Option<u32>,
    /// Tracks to skip, for the next page.
    pub offset: Option<u32>,
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct FindAlbums {
    /// Words from the title or artist. All must match.
    pub query: Option<String>,
    pub genre: Option<String>,
    pub year_from: Option<u16>,
    pub year_to: Option<u16>,
    pub order: FindOrder,
    /// 1 to 200 albums, 50 when left out.
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TrackId {
    pub track_id: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PlaylistId {
    pub playlist_id: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreatePlaylist {
    pub name: String,
    /// Ids from find_tracks, in playing order.
    pub track_ids: Vec<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChangePlaylist {
    pub playlist_id: String,
    /// The new name.
    pub name: Option<String>,
    /// Entry ids from get_playlist to take out.
    #[serde(default)]
    pub remove_entry_ids: Vec<String>,
    /// Track ids to add at the end.
    #[serde(default)]
    pub add_track_ids: Vec<String>,
    /// Replaces every track, for example to change the order. Not together with the other two.
    pub replace_track_ids: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SaveLyrics {
    pub track_id: String,
    /// LRC lines such as `[01:02.50] Words`, or plain text without times.
    pub text: String,
}

/// Tags that are left out stay. An empty text or the number 0 clears a tag.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EditTags {
    /// 1 to 100 tracks that all get these values.
    pub track_ids: Vec<String>,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub album_artist: Option<String>,
    pub genre: Option<String>,
    pub year: Option<u16>,
    pub track_number: Option<u32>,
    pub disc_number: Option<u32>,
}
