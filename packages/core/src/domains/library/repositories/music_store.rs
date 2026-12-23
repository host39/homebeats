use async_trait::async_trait;
use jiff::Timestamp;

use crate::domains::library::entities::{Artwork, AudioFile, TagChanges, TrackPath};
use crate::shared::errors::DomainResult;

/// A music file found on disk.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StoredFile {
    pub path: TrackPath,
    pub size: u64,
    pub modified_at: Timestamp,
    /// The time of the `.lrc` file beside it.
    pub lyrics_modified_at: Option<Timestamp>,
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
    /// Changes tags inside the file, which keeps its format and everything else in it. Returns
    /// what the file holds now. Fails with a validation error when it cannot carry tags.
    async fn write_tags(&self, path: &TrackPath, changes: &TagChanges) -> DomainResult<AudioFile>;
    /// The cover inside the file, or else the image in its folder.
    async fn read_artwork(&self, path: &TrackPath) -> DomainResult<Option<Artwork>>;
    /// Replaces the cover inside the file, or removes it.
    async fn write_artwork(
        &self,
        path: &TrackPath,
        artwork: Option<&Artwork>,
    ) -> DomainResult<AudioFile>;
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
