use jiff::Timestamp;
use uuid::Uuid;

use crate::domains::library::Track;
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::types::UserId;

pub const MAX_PLAYLIST_NAME_CHARS: usize = 200;
pub const MAX_PLAYLIST_TRACKS: usize = 10_000;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Playlist {
    pub id: Uuid,
    pub owner: UserId,
    pub name: String,
    /// Grows with every change, so a device fetches only what is new to it.
    pub revision: u64,
    pub track_count: u64,
    pub duration_ms: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// One place in a playlist. The same track may stand in several.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlaylistEntry {
    pub id: Uuid,
    pub track: Track,
}

/// The trimmed name, on one line.
pub fn playlist_name(name: &str) -> DomainResult<String> {
    let name = name.trim();
    let length = name.chars().count();
    if length == 0 || length > MAX_PLAYLIST_NAME_CHARS || name.contains(char::is_control) {
        return Err(DomainError::validation(format!(
            "A playlist name has 1 to {MAX_PLAYLIST_NAME_CHARS} characters on one line."
        ))
        .with_field("name"));
    }
    Ok(name.to_owned())
}
