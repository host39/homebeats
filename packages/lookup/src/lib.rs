//! Lookups in public music databases, behind the `MusicCatalog` port of `homebeats-core`.
//!
//! Tags come from MusicBrainz, covers from the Cover Art Archive, and lyrics from LRCLIB. None
//! of them needs an account. A request carries the names being looked up and nothing about the
//! person or the server.

mod client;
mod lrclib;
mod music_brainz;

use async_trait::async_trait;
use homebeats_core::{
    Artwork, DomainResult, LyricsSuggestion, MusicCatalog, RecordingQuery, ReleaseSuggestion,
    TagSuggestion,
};
use uuid::Uuid;

use crate::client::Client;
use crate::music_brainz::Pace;

/// Where the databases answer.
#[derive(Clone, Debug)]
struct Addresses {
    music_brainz: String,
    cover_art: String,
    lrclib: String,
}

impl Default for Addresses {
    fn default() -> Self {
        Self {
            music_brainz: "https://musicbrainz.org/ws/2".to_owned(),
            cover_art: "https://coverartarchive.org".to_owned(),
            lrclib: "https://lrclib.net/api".to_owned(),
        }
    }
}

pub struct PublicCatalog {
    client: Client,
    addresses: Addresses,
    pace: Pace,
}

impl PublicCatalog {
    /// `contact` is an address or a page of the operator, which MusicBrainz asks for so that it
    /// can write before it blocks a server.
    pub fn new(contact: Option<&str>) -> DomainResult<Self> {
        Ok(Self {
            client: Client::new(contact, true)?,
            addresses: Addresses::default(),
            pace: Pace::default(),
        })
    }
}

#[async_trait]
impl MusicCatalog for PublicCatalog {
    async fn recordings(&self, query: &RecordingQuery) -> DomainResult<Vec<TagSuggestion>> {
        self.pace.wait().await;
        music_brainz::recordings(&self.client, &self.addresses.music_brainz, query).await
    }

    async fn releases(
        &self,
        title: &str,
        artist: Option<&str>,
    ) -> DomainResult<Vec<ReleaseSuggestion>> {
        self.pace.wait().await;
        music_brainz::releases(&self.client, &self.addresses.music_brainz, title, artist).await
    }

    async fn artwork(&self, release_id: Uuid) -> DomainResult<Option<Artwork>> {
        music_brainz::artwork(&self.client, &self.addresses.cover_art, release_id).await
    }

    async fn lyrics(&self, query: &RecordingQuery) -> DomainResult<Vec<LyricsSuggestion>> {
        lrclib::lyrics(&self.client, &self.addresses.lrclib, query).await
    }
}

#[cfg(test)]
mod tests;
