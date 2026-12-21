//! Sign-in for players that speak the Subsonic protocol.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// The account's player password, without the password itself.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct PlayerPasswordResponse {
    pub username: String,
    pub created_at: String,
}

/// A new player password. It is shown this once.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct NewPlayerPasswordResponse {
    pub username: String,
    pub password: String,
    pub created_at: String,
}
