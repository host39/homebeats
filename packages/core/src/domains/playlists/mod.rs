//! Playlists: one owner each, the same on every device, portable as M3U.

mod m3u;
mod playlist;
mod playlist_repository;
mod playlist_service;

pub use crate::domains::playlists::m3u::{M3uFile, find_paths};
pub use crate::domains::playlists::playlist::{
    MAX_PLAYLIST_NAME_CHARS, MAX_PLAYLIST_TRACKS, Playlist, PlaylistEntry, playlist_name,
};
pub use crate::domains::playlists::playlist_repository::PlaylistRepository;
pub use crate::domains::playlists::playlist_service::{ImportedPlaylist, PlaylistService};
