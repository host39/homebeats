//! Changing tags and artwork, and suggestions from public music databases.

use serde::{Deserialize, Deserializer, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::library::{LyricsResponse, TrackResponse};

/// `PATCH /api/v1/tracks`: makes the same changes to every track.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EditTracksRequest {
    /// 1 to 100 tracks.
    pub track_ids: Vec<String>,
    pub changes: TagChangesRequest,
}

/// A field that is left out keeps its value, and `null` clears it.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct TagChangesRequest {
    #[serde(deserialize_with = "sent", skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<String>)]
    pub title: Option<Option<String>>,
    #[serde(deserialize_with = "sent", skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<String>)]
    pub artist: Option<Option<String>>,
    #[serde(deserialize_with = "sent", skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<String>)]
    pub album: Option<Option<String>>,
    #[serde(deserialize_with = "sent", skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<String>)]
    pub album_artist: Option<Option<String>>,
    #[serde(deserialize_with = "sent", skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<String>)]
    pub genre: Option<Option<String>>,
    #[serde(deserialize_with = "sent", skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<u16>)]
    pub year: Option<Option<u16>>,
    #[serde(deserialize_with = "sent", skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<u32>)]
    pub track_number: Option<Option<u32>>,
    #[serde(deserialize_with = "sent", skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<u32>)]
    pub disc_number: Option<Option<u32>>,
    /// Marks a compilation of various artists.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compilation: Option<bool>,
}

/// Tells a field sent as `null` from one that is left out.
fn sent<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<Option<T>>, D::Error> {
    Option::deserialize(deserializer).map(Some)
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct EditedTracksResponse {
    /// The tracks as they are now. An edit can move a track to another album or artist.
    pub tracks: Vec<TrackResponse>,
    /// Tracks whose file could not be changed.
    pub failed: Vec<FailedEditResponse>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct FailedEditResponse {
    pub track_id: String,
    pub message: String,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
#[into_params(parameter_in = Query)]
pub struct ArtworkQuery {
    /// Fits the image into a square of about this many pixels: 32 to 1200. The original when
    /// left out.
    pub size: Option<u32>,
}

/// Tags of a matching recording, to review and save with an edit.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct TagSuggestionResponse {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub album_artist: Option<String>,
    pub genre: Option<String>,
    pub year: Option<u16>,
    pub track_number: Option<u32>,
    pub disc_number: Option<u32>,
    pub compilation: bool,
    pub duration_ms: Option<u64>,
    /// Loads the album's cover from `/releases/{id}/artwork`.
    pub release_id: String,
}

/// An album whose cover `/releases/{id}/artwork` loads.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ReleaseSuggestionResponse {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub year: Option<u16>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct LyricsSuggestionResponse {
    pub title: String,
    pub artist: String,
    pub album: Option<String>,
    pub duration_ms: Option<u64>,
    pub lyrics: LyricsResponse,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn null_clears_and_absence_keeps() {
        let changes: TagChangesRequest =
            serde_json::from_str(r#"{"genre":null,"year":1999}"#).expect("valid");
        assert_eq!(changes.title, None);
        assert_eq!(changes.genre, Some(None));
        assert_eq!(changes.year, Some(Some(1999)));
        let text = serde_json::to_string(&changes).expect("serialized");
        assert_eq!(text, r#"{"genre":null,"year":1999}"#);
    }
}
