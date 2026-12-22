//! Play histories, encrypted on the listener's devices.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// A part of a history, without its content.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ChapterVersionResponse {
    pub id: String,
    /// Another one after every write.
    pub version: String,
    /// The id of the key that sealed it.
    pub kid: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ChapterResponse {
    pub id: String,
    pub version: String,
    pub kid: String,
    /// The plays, encrypted. Only the listener's devices can read them.
    pub sealed: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SaveChapterRequest {
    /// The version this replaces. `null` for a new chapter.
    #[schema(required)]
    pub replaces: Option<String>,
    pub kid: String,
    pub sealed: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, utoipa::IntoParams)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct DeleteChapterQuery {
    /// The version the device knows.
    pub version: String,
}
