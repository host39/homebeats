use std::collections::HashSet;

use async_trait::async_trait;
use jiff::Timestamp;
use uuid::Uuid;

use crate::domains::library::entities::{
    Album, Artist, AudioFormat, ChangeCursor, Folder, Genre, LibraryChanges, LibrarySummary,
    Lyrics, LyricsMatch, Track, TrackPath,
};
use crate::shared::errors::DomainResult;
use crate::shared::types::{PaginatedResult, PaginationOptions, UserId};

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ArtistQuery {
    /// Folded words the name must contain ([`crate::search_terms`]).
    pub terms: Vec<String>,
    pub page: PaginationOptions,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AlbumSort {
    #[default]
    Title,
    Artist,
    Added,
    /// Newest first.
    Year,
    Oldest,
    Random,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct AlbumQuery {
    pub terms: Vec<String>,
    pub artist_id: Option<Uuid>,
    pub genre: Option<String>,
    /// First and last year.
    pub years: Option<(u16, u16)>,
    pub sort: AlbumSort,
    pub page: PaginationOptions,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TrackSort {
    /// Album artist, album, disc, and track number: the order of a record shelf.
    #[default]
    Album,
    Title,
    Added,
    /// Titles with every searched word first, then the order of `Album`.
    Match,
    Random,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TrackQuery {
    pub terms: Vec<String>,
    pub album_id: Option<Uuid>,
    /// Tracks by this artist, and tracks on this artist's albums.
    pub artist_id: Option<Uuid>,
    pub genre: Option<String>,
    /// First and last year.
    pub years: Option<(u16, u16)>,
    /// Tracks directly in this folder; an empty path is the music folder itself.
    pub folder: Option<String>,
    pub format: Option<AudioFormat>,
    pub sort: TrackSort,
    pub page: PaginationOptions,
}

/// What a scan compares a file on disk with.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IndexedFile {
    pub id: Uuid,
    pub path: TrackPath,
    pub size: u64,
    pub modified_at: Timestamp,
    /// The time of the lyrics file at the last scan.
    pub lyrics_modified_at: Option<Timestamp>,
    pub fingerprint: String,
    pub added_at: Timestamp,
    pub uploaded_by: Option<UserId>,
    /// The file was gone at the last scan. The track keeps its id for when the file returns.
    pub missing: bool,
}

/// The index of the music folder. Reads leave out tracks whose file is missing.
#[async_trait]
pub trait LibraryRepository: Send + Sync {
    async fn summary(&self) -> DomainResult<LibrarySummary>;
    async fn artists(&self, query: &ArtistQuery) -> DomainResult<PaginatedResult<Artist>>;
    async fn artist(&self, id: Uuid) -> DomainResult<Option<Artist>>;
    async fn albums(&self, query: &AlbumQuery) -> DomainResult<PaginatedResult<Album>>;
    async fn album(&self, id: Uuid) -> DomainResult<Option<Album>>;
    async fn tracks(&self, query: &TrackQuery) -> DomainResult<PaginatedResult<Track>>;
    async fn track(&self, id: Uuid) -> DomainResult<Option<Track>>;
    /// Which of these tracks exist, whether or not their file is there.
    async fn known_tracks(&self, ids: &[Uuid]) -> DomainResult<HashSet<Uuid>>;
    /// The next changes after `since`, at most `limit`. Starts over without a cursor or with one
    /// of another index.
    async fn changes(
        &self,
        since: Option<ChangeCursor>,
        limit: u32,
    ) -> DomainResult<LibraryChanges>;
    async fn genres(&self) -> DomainResult<Vec<Genre>>;
    /// The folders directly below `parent`; an empty path is the music folder itself.
    async fn folders(&self, parent: &str) -> DomainResult<Vec<Folder>>;

    async fn folders_named(&self, terms: &[String], limit: u32) -> DomainResult<Vec<Folder>>;
    /// Tracks with a line of lyrics that contains the folded `phrase`.
    async fn lyrics_with(&self, phrase: &str, limit: u32) -> DomainResult<Vec<LyricsMatch>>;

    async fn files(&self) -> DomainResult<Vec<IndexedFile>>;
    async fn file(&self, path: &TrackPath) -> DomainResult<Option<IndexedFile>>;
    async fn files_like(&self, fingerprint: &str) -> DomainResult<Vec<IndexedFile>>;
    /// Adds or replaces the track, along with the album and artists its tags name. The ids in
    /// `track` other than its own are ignored; the result carries the real ones.
    async fn save(&self, track: &Track) -> DomainResult<Track>;
    /// Keeps the words for searching, with the time of the lyrics file, and tells clients that
    /// the lyrics changed.
    async fn save_lyrics(
        &self,
        id: Uuid,
        lyrics: Option<&Lyrics>,
        modified_at: Option<Timestamp>,
    ) -> DomainResult<()>;
    async fn mark_missing(&self, id: Uuid) -> DomainResult<()>;
    async fn delete(&self, id: Uuid) -> DomainResult<()>;
}
