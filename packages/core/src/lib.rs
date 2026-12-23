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
pub use crate::domains::history::{
    AccountKeys, Chapter, ChapterVersion, HistoryRepository, HistoryService, MAX_CHAPTERS,
    MAX_SEALED_BYTES, NewChapter,
};
pub use crate::domains::imports::{
    ImportItem, ImportJob, ImportOutcome, ImportRequest, ImportService, ImportState,
    SourceDownload, SourceImporter, SourceItem,
};
pub use crate::domains::library::{
    Album, AlbumQuery, AlbumSort, Artist, ArtistQuery, Artwork, AudioFile, AudioFormat,
    AudioProperties, ChangeCursor, EditOutcome, EditService, FailedEdit, Folder, Genre,
    ImageFormat, IndexedFile, LibraryChanges, LibraryRepository, LibraryService, LibrarySummary,
    LyricLine, Lyrics, LyricsMatch, LyricsService, MAX_ARTWORK_BYTES, MAX_EDITED_TRACKS,
    MAX_LYRICS_BYTES, MusicStore, ScanReport, ScanService, ScanStatus, SearchResults, StagedUpload,
    StoredFile, TagChanges, Track, TrackPath, TrackQuery, TrackSort, TrackTags, UNKNOWN_ALBUM,
    UNKNOWN_ARTIST, UploadOutcome, UploadService, VARIOUS_ARTISTS, fold, folders_named,
    search_terms,
};
pub use crate::domains::lookup::{
    LookupService, LyricsSuggestion, MusicCatalog, RecordingQuery, ReleaseSuggestion, TagSuggestion,
};
pub use crate::domains::players::{
    NewPlayerPassword, PlayerCipher, PlayerPassword, PlayerPasswordRepository, PlayerProof,
    PlayerService,
};
pub use crate::domains::playlists::{
    ImportedPlaylist, MAX_PLAYLIST_TRACKS, Playlist, PlaylistEntry, PlaylistRepository,
    PlaylistService,
};
pub use crate::domains::shares::{
    MAX_SHARE_DAYS, NewShare, Share, ShareLinks, ShareRepository, ShareService, ShareSubject,
};
// Ports (interfaces implemented by adapters in other crates)
pub use crate::ports::logger::LogLevel;
// Shared errors and types
pub use crate::shared::constants::{DEFAULT_PAGE_SIZE, MAX_PAGE_SIZE};
pub use crate::shared::errors::{BoxError, Context, DomainError, DomainResult};
pub use crate::shared::types::{Actor, Environment, PaginatedResult, PaginationOptions, UserId};
