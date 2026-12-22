//! What a native app says about its own device. The app answers these itself (`packages/device`),
//! never the server.

use serde::{Deserialize, Serialize};

/// `GET /device`
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct DeviceResponse {
    /// `https://music.example.com`; `null` until one is chosen.
    pub server: Option<String>,
    /// Whether the server answered lately.
    pub online: bool,
    pub downloads: Downloads,
    /// Where the copies are.
    pub folder: String,
    /// Whether the person can choose another folder.
    pub folder_changeable: bool,
    pub sync: SyncResponse,
}

/// How far the device's copies are.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SyncResponse {
    pub running: bool,
    /// Tracks this device should have.
    pub wanted: u64,
    pub ready: u64,
    /// Tracks the server could not deliver in the last sync. The next one tries again.
    pub failed: u64,
    /// Why the last sync stopped.
    pub problem: Option<String>,
}

/// `PUT /device/server`
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChooseServerRequest {
    pub address: String,
}

/// `PUT /device/downloads`: what one device keeps.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum Downloads {
    #[default]
    Everything,
    Selected(Selection),
    /// Only stream. Copies made earlier are deleted.
    Nothing,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct Selection {
    /// Names, because an artist's tracks and albums carry only the name.
    pub artists: Vec<String>,
    /// Ids, as the rest.
    pub albums: Vec<String>,
    pub playlists: Vec<String>,
    pub tracks: Vec<String>,
}

/// `GET /device/key`: the unlocked key of the signed-in person's encrypted history.
#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct DeviceKeyResponse {
    /// `null` when the system keeps none.
    pub key: Option<String>,
}

/// `PUT /device/key`
#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KeepDeviceKeyRequest {
    pub key: String,
}

/// `POST /device/files`
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SaveFileQuery {
    pub name: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SavedFileResponse {
    /// Where the file is now.
    pub path: String,
}
