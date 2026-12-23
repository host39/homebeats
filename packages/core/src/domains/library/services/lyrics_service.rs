use std::sync::Arc;

use tokio::sync::Mutex;
use uuid::Uuid;

use crate::domains::library::entities::{Lyrics, Track};
use crate::domains::library::repositories::{LibraryRepository, MusicStore};
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::types::Actor;

/// Lyrics live beside the music as `.lrc` files, where other players find them too.
pub struct LyricsService {
    library: Arc<dyn LibraryRepository>,
    store: Arc<dyn MusicStore>,
    changes: Arc<Mutex<()>>,
}

impl LyricsService {
    pub fn new(
        library: Arc<dyn LibraryRepository>,
        store: Arc<dyn MusicStore>,
        changes: Arc<Mutex<()>>,
    ) -> Self {
        Self {
            library,
            store,
            changes,
        }
    }

    /// The `.lrc` file's lyrics, or else those in the music file's tags.
    pub async fn get(&self, id: Uuid) -> DomainResult<Option<Lyrics>> {
        let track = self.track(id).await?;
        let text = self.store.read_lyrics(&track.path).await?;
        // An empty or oversized file from elsewhere counts as no lyrics.
        Ok(text.and_then(|text| Lyrics::parse(&text).ok()))
    }

    pub async fn save(&self, actor: Actor, id: Uuid, text: &str) -> DomainResult<Lyrics> {
        let lyrics = Lyrics::parse(text)?;
        let _change = self.changes.lock().await;
        let track = self.changeable(actor, id).await?;
        let content = format!("{}\n", lyrics.text());
        self.store.write_lyrics(&track.path, &content).await?;
        self.index(&track).await?;
        Ok(lyrics)
    }

    /// Deletes the `.lrc` file. Lyrics in the music file's tags stay.
    pub async fn delete(&self, actor: Actor, id: Uuid) -> DomainResult<()> {
        let _change = self.changes.lock().await;
        let track = self.changeable(actor, id).await?;
        self.store.delete_lyrics(&track.path).await?;
        self.index(&track).await
    }

    /// The next scan adds the time of the file.
    async fn index(&self, track: &Track) -> DomainResult<()> {
        let text = self.store.read_lyrics(&track.path).await?;
        let lyrics = text.and_then(|text| Lyrics::parse(&text).ok());
        let saved = self.library.save_lyrics(track.id, lyrics.as_ref(), None);
        saved.await
    }

    async fn track(&self, id: Uuid) -> DomainResult<Track> {
        let track = self.library.track(id).await?;
        track.ok_or_else(|| DomainError::not_found("Track", id))
    }

    async fn changeable(&self, actor: Actor, id: Uuid) -> DomainResult<Track> {
        let track = self.track(id).await?;
        if track.changeable_by(actor) {
            return Ok(track);
        }
        Err(DomainError::forbidden(
            "Only a manager or the person who uploaded a track can change its lyrics.",
        ))
    }
}
