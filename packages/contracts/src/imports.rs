//! Imports of audio from websites.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StartImportRequest {
    /// The page of a track, album, or playlist.
    pub address: String,
    /// Imports the whole playlist or album the page belongs to, not only one track.
    pub whole_list: bool,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum ImportStatus {
    /// Other imports run first.
    Waiting,
    Running,
    /// Everything was tried. Look at the items for what failed.
    Done,
    Failed,
    Canceled,
}

/// `added` and `known` carry a track. `failed` carries a problem.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum ImportItemStatus {
    Added,
    /// The library already had this file.
    Known,
    Failed,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ImportItemResponse {
    pub title: Option<String>,
    pub status: ImportItemStatus,
    pub track_id: Option<String>,
    /// Why it failed, for the person.
    pub problem: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ImportResponse {
    pub id: String,
    pub address: String,
    pub whole_list: bool,
    pub status: ImportStatus,
    /// What has been handled so far.
    pub items: Vec<ImportItemResponse>,
    /// Why the whole import failed.
    pub problem: Option<String>,
    pub created_at: String,
}
