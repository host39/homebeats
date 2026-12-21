//! Offline music for the native apps.
//!
//! The device keeps an index of the library and copies of the chosen tracks. The copies are the
//! server's own files in `Album Artist/Album` folders that people can open with other programs.
//! See `docs/adr/010-offline-downloads.md`.

mod client;
mod copies;
mod error;
mod index;
mod offline_library;
mod settings;

pub use crate::client::ServerClient;
pub use crate::error::{OfflineError, OfflineResult};
pub use crate::index::StoredPlaylist;
pub use crate::offline_library::{OfflineLibrary, OfflineStatus};
pub use crate::settings::{Downloads, OfflineSettings, Selection};
