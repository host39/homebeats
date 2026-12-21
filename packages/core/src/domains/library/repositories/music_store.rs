use async_trait::async_trait;
use jiff::Timestamp;

use crate::domains::library::entities::{AudioFile, TrackPath};
use crate::shared::errors::DomainResult;

/// A music file found on disk.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StoredFile {
    pub path: TrackPath,
    pub size: u64,
    pub modified_at: Timestamp,
}

/// The music folder on the server.
#[async_trait]
pub trait MusicStore: Send + Sync {
    /// Every music file below the folder. Hidden files and symbolic links are left out.
    async fn list(&self) -> DomainResult<Vec<StoredFile>>;
    /// Fails with a validation error for a file that is no readable music.
    async fn read(&self, path: &TrackPath) -> DomainResult<AudioFile>;
    async fn exists(&self, path: &TrackPath) -> DomainResult<bool>;
    /// Deletes the file and its lyrics.
    async fn delete(&self, path: &TrackPath) -> DomainResult<()>;
    /// The text of the `.lrc` file beside the track, or else the lyrics in its tags.
    async fn read_lyrics(&self, path: &TrackPath) -> DomainResult<Option<String>>;
    /// Writes the `.lrc` file beside the track.
    async fn write_lyrics(&self, path: &TrackPath, text: &str) -> DomainResult<()>;
    async fn delete_lyrics(&self, path: &TrackPath) -> DomainResult<()>;
    /// Opens a new upload, outside the listed files until it is placed.
    async fn stage(&self) -> DomainResult<Box<dyn StagedUpload>>;
}

/// An upload being received. Dropping it discards what arrived.
#[async_trait]
pub trait StagedUpload: Send {
    async fn write(&mut self, chunk: &[u8]) -> DomainResult<()>;
    /// Reads the received file. Fails with a validation error when it is no readable music.
    async fn read(&mut self) -> DomainResult<AudioFile>;
    /// Whether the received file has the same bytes as the one at `path`.
    async fn matches(&mut self, path: &TrackPath) -> DomainResult<bool>;
    /// Moves the file to `path`. Returns `false` and keeps the upload when the place is taken.
    async fn place(&mut self, path: &TrackPath) -> DomainResult<bool>;
}
