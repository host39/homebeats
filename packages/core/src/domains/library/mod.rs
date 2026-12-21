//! The shared music library: the files in the server's music folder and the index of their tags.
//!
//! The files are the source of truth. The index is rebuilt from their tags by a scan, so the
//! music stays usable without Homebeats.

pub mod entities;
pub mod repositories;
pub mod services;
#[cfg(test)]
pub mod testing;

pub use crate::domains::library::entities::*;
pub use crate::domains::library::repositories::{
    AlbumQuery, AlbumSort, ArtistQuery, IndexedFile, LibraryRepository, MusicStore, StagedUpload,
    StoredFile, TrackQuery, TrackSort,
};
pub use crate::domains::library::services::{
    EditOutcome, EditService, FailedEdit, LibraryService, LyricsService, MAX_EDITED_TRACKS,
    ScanReport, ScanService, ScanStatus, SearchResults, UploadOutcome, UploadService,
};
