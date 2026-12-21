use async_trait::async_trait;
use uuid::Uuid;

use crate::domains::library::{Artwork, Lyrics, TrackTags};
use crate::shared::errors::DomainResult;

/// What is known about the track to look up.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecordingQuery {
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub duration_ms: u64,
}

/// Tags of a recording as one release carries it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TagSuggestion {
    pub tags: TrackTags,
    pub duration_ms: Option<u64>,
    /// The release whose cover belongs to these tags.
    pub release_id: Uuid,
}

/// An album whose cover can be fetched.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReleaseSuggestion {
    pub id: Uuid,
    pub title: String,
    pub artist: String,
    pub year: Option<u16>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LyricsSuggestion {
    pub title: String,
    pub artist: String,
    pub album: Option<String>,
    pub duration_ms: Option<u64>,
    pub lyrics: Lyrics,
}

/// Public databases of music. Best matches come first.
#[async_trait]
pub trait MusicCatalog: Send + Sync {
    async fn recordings(&self, query: &RecordingQuery) -> DomainResult<Vec<TagSuggestion>>;
    async fn releases(
        &self,
        title: &str,
        artist: Option<&str>,
    ) -> DomainResult<Vec<ReleaseSuggestion>>;
    async fn artwork(&self, release_id: Uuid) -> DomainResult<Option<Artwork>>;
    async fn lyrics(&self, query: &RecordingQuery) -> DomainResult<Vec<LyricsSuggestion>>;
}
