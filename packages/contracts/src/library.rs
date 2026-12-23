//! The music library: browsing, searching, uploading, and scanning.

use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

/// `GET /api/v1/library`: what the library holds and the state of the last scan.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct LibraryResponse {
    pub artist_count: u64,
    pub album_count: u64,
    pub track_count: u64,
    pub duration_ms: u64,
    /// Bytes on disk.
    pub size: u64,
    /// Years of the albums, newest first.
    pub years: Vec<u16>,
    /// Formats of the tracks, as `flac`.
    pub formats: Vec<String>,
    pub scan: ScanResponse,
    /// Whether the server can import from websites.
    pub imports_available: bool,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ScanResponse {
    pub running: bool,
    /// When the last scan ended; `null` until one has since the server started.
    pub finished_at: Option<String>,
    /// Why the last scan failed.
    pub problem: Option<String>,
    pub added: u64,
    pub updated: u64,
    pub moved: u64,
    pub missing: u64,
    pub unreadable: u64,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ArtistResponse {
    pub id: String,
    pub name: String,
    pub album_count: u64,
    /// Tracks on the artist's own albums.
    pub track_count: u64,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct AlbumResponse {
    pub id: String,
    pub artist_id: String,
    pub title: String,
    pub artist: String,
    pub genre: Option<String>,
    pub year: Option<u16>,
    pub track_count: u64,
    pub duration_ms: u64,
    pub added_at: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct TrackResponse {
    pub id: String,
    pub album_id: String,
    pub artist_id: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub album_artist: String,
    pub genre: Option<String>,
    pub year: Option<u16>,
    pub track_number: Option<u32>,
    pub disc_number: Option<u32>,
    pub duration_ms: u64,
    pub content_type: String,
    pub bitrate_kbps: Option<u32>,
    pub sample_rate: Option<u32>,
    pub channels: Option<u8>,
    /// Bits of each sample, for lossless files.
    pub bit_depth: Option<u8>,
    /// Bytes of the file.
    pub size: u64,
    /// The file's place below the music folder, with `/` between folders.
    pub path: String,
    pub added_at: String,
    /// When the file last changed.
    pub modified_at: String,
    /// Whether the caller may edit and delete the track.
    pub changeable: bool,
}

/// `GET /api/v1/changes`: what a client that keeps a copy of the library has missed.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ChangesResponse {
    /// New and changed tracks. New lyrics count as a change.
    pub tracks: Vec<TrackResponse>,
    /// Ids of tracks that are gone.
    pub removed: Vec<String>,
    /// Send as `since` to ask for what comes after these changes.
    pub cursor: String,
    /// Whether there are more changes to ask for now.
    pub more: bool,
    /// These changes start with an empty library: forget every track known before.
    pub from_start: bool,
}

#[derive(Clone, Debug, Default, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct ListChangesQuery {
    /// The last cursor; left out for the whole library.
    pub since: Option<String>,
    /// 1 to 500, 500 when left out.
    pub limit: Option<u32>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct GenreResponse {
    pub name: String,
    pub album_count: u64,
    pub track_count: u64,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct FolderResponse {
    pub name: String,
    pub path: String,
    /// Tracks in the folder and everything below it.
    pub track_count: u64,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SearchResponse {
    pub artists: Vec<ArtistResponse>,
    pub albums: Vec<AlbumResponse>,
    pub tracks: Vec<TrackResponse>,
    /// Folders whose own name matches.
    pub folders: Vec<FolderResponse>,
    /// Tracks with the words in a line of their lyrics.
    pub lyrics: Vec<LyricsMatchResponse>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct LyricsMatchResponse {
    pub track: TrackResponse,
    /// The line of the lyrics that matches.
    pub line: String,
}

/// `POST /api/v1/media-tickets`: opens the stream, download, and artwork routes to players that load an
/// address without headers.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct MediaTicketResponse {
    /// Send as the `ticket` query parameter.
    pub ticket: String,
    pub expires_at: String,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum AlbumOrder {
    #[default]
    Title,
    Artist,
    Added,
    Year,
    Random,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum TrackOrder {
    /// By album artist, album, disc, and track number.
    #[default]
    Album,
    Title,
    Added,
    Random,
}

#[derive(Clone, Debug, Default, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct ListArtistsQuery {
    /// Words the name contains, ignoring case and accents.
    pub search: Option<String>,
    /// 1 to 500, 50 when left out.
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

#[derive(Clone, Debug, Default, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct ListAlbumsQuery {
    /// Words the title or artist contains, ignoring case and accents.
    pub search: Option<String>,
    pub artist_id: Option<String>,
    pub genre: Option<String>,
    pub year: Option<u16>,
    #[serde(default)]
    #[param(inline)]
    pub order: AlbumOrder,
    /// 1 to 500, 50 when left out.
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

#[derive(Clone, Debug, Default, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct ListTracksQuery {
    /// Words the title, album, or artist contains, ignoring case and accents.
    pub search: Option<String>,
    pub album_id: Option<String>,
    /// Tracks by the artist and tracks on the artist's albums.
    pub artist_id: Option<String>,
    pub genre: Option<String>,
    /// Tracks directly in this folder; empty for the music folder itself.
    pub folder: Option<String>,
    /// A format of the library, as `flac`.
    pub format: Option<String>,
    #[serde(default)]
    #[param(inline)]
    pub order: TrackOrder,
    /// 1 to 500, 50 when left out.
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

#[derive(Clone, Debug, Default, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct ListFoldersQuery {
    /// Lists the folders directly below this one; empty for the music folder itself.
    #[serde(default)]
    pub parent: String,
}

#[derive(Clone, Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct SearchQuery {
    pub query: String,
    /// Results of each kind, 1 to 100, 20 when left out.
    pub limit: Option<u32>,
}

#[derive(Clone, Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct UploadTrackQuery {
    /// The file's name on the device. It titles a file without a title tag.
    pub file_name: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct LyricLineResponse {
    /// When the line is sung; `null` in plain lyrics.
    pub start_ms: Option<u64>,
    pub text: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct LyricsResponse {
    /// Whether the lines carry times.
    pub synced: bool,
    pub lines: Vec<LyricLineResponse>,
    /// The LRC text, for editing.
    pub text: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SaveLyricsRequest {
    /// LRC, or plain text without times.
    pub text: String,
}
