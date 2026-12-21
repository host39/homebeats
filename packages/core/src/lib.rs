//! Domain layer: entities, services, repository ports, and shared errors.
//!
//! Add business domains under `src/domains/<name>/` and re-export them here.
//! See `docs/adr/001-domain-driven-design.md` for the layout and workflow.
//!
//! This crate must not depend on HTTP, database, or logging implementations.

pub mod domains;
pub mod ports;
pub mod shared;

// Domains
pub use crate::domains::library::{
    Album, AlbumQuery, AlbumSort, Artist, ArtistQuery, AudioFile, AudioFormat, AudioProperties,
    Folder, Genre, IndexedFile, LibraryRepository, LibraryService, LibrarySummary, LyricLine,
    Lyrics, LyricsService, MAX_LYRICS_BYTES, MusicStore, ScanReport, ScanService, ScanStatus,
    SearchResults, StagedUpload, StoredFile, Track, TrackPath, TrackQuery, TrackSort, TrackTags,
    UNKNOWN_ALBUM, UNKNOWN_ARTIST, UploadOutcome, UploadService, VARIOUS_ARTISTS, fold,
    search_terms,
};
pub use crate::domains::playlists::{
    ImportedPlaylist, MAX_PLAYLIST_TRACKS, Playlist, PlaylistEntry, PlaylistRepository,
    PlaylistService,
};
// Ports (interfaces implemented by adapters in other crates)
pub use crate::ports::logger::LogLevel;
// Shared errors and types
pub use crate::shared::constants::{DEFAULT_PAGE_SIZE, MAX_PAGE_SIZE};
pub use crate::shared::errors::{BoxError, Context, DomainError, DomainResult};
pub use crate::shared::types::{Actor, Environment, PaginatedResult, PaginationOptions, UserId};
