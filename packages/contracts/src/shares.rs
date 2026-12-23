//! Links that send music to people without an account.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum ShareKind {
    Track,
    Album,
    Playlist,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateShareRequest {
    pub kind: ShareKind,
    /// The id of the track, album, or playlist.
    pub subject_id: String,
    /// How long the link works, up to 30 days.
    pub days: u16,
    /// Whether the link also saves the files, or only plays them.
    pub downloadable: bool,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ShareResponse {
    pub id: String,
    pub kind: ShareKind,
    pub subject_id: String,
    pub name: String,
    pub downloadable: bool,
    /// The secret part of the link: the page is `/shared/{token}`.
    pub token: String,
    pub created_at: String,
    pub expires_at: String,
}

/// What a link shows to whoever has it.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SharedMusicResponse {
    pub kind: ShareKind,
    pub name: String,
    pub downloadable: bool,
    pub expires_at: String,
    pub tracks: Vec<SharedTrackResponse>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SharedTrackResponse {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    #[cfg_attr(test, ts(type = "number"))]
    pub duration_ms: u64,
    #[cfg_attr(test, ts(type = "number"))]
    pub size: u64,
}
