use std::sync::Arc;

use uuid::Uuid;

use crate::domains::library::{Artwork, LibraryRepository, Track, VARIOUS_ARTISTS};
use crate::domains::lookup::music_catalog::{
    LyricsSuggestion, MusicCatalog, RecordingQuery, ReleaseSuggestion, TagSuggestion,
};
use crate::shared::errors::{DomainError, DomainResult};

/// Lookups happen only when a person asks for one, and send the names of that track or album.
pub struct LookupService {
    library: Arc<dyn LibraryRepository>,
    /// `None` while the operator has lookups turned off.
    catalog: Option<Arc<dyn MusicCatalog>>,
}

impl LookupService {
    pub fn new(
        library: Arc<dyn LibraryRepository>,
        catalog: Option<Arc<dyn MusicCatalog>>,
    ) -> Self {
        Self { library, catalog }
    }

    pub async fn tags(&self, track_id: Uuid) -> DomainResult<Vec<TagSuggestion>> {
        let catalog = self.catalog()?;
        let query = query(self.track(track_id).await?);
        catalog.recordings(&query).await
    }

    pub async fn lyrics(&self, track_id: Uuid) -> DomainResult<Vec<LyricsSuggestion>> {
        let catalog = self.catalog()?;
        let query = query(self.track(track_id).await?);
        catalog.lyrics(&query).await
    }

    /// Releases whose cover may fit the album.
    pub async fn releases(&self, album_id: Uuid) -> DomainResult<Vec<ReleaseSuggestion>> {
        let catalog = self.catalog()?;
        let album = self.library.album(album_id).await?;
        let album = album.ok_or_else(|| DomainError::not_found("Album", album_id))?;
        let artist = (album.artist != VARIOUS_ARTISTS).then_some(album.artist.as_str());
        catalog.releases(&album.title, artist).await
    }

    pub async fn artwork(&self, release_id: Uuid) -> DomainResult<Artwork> {
        let artwork = self.catalog()?.artwork(release_id).await?;
        artwork.ok_or_else(|| DomainError::not_found("Artwork", release_id))
    }

    fn catalog(&self) -> DomainResult<&dyn MusicCatalog> {
        self.catalog.as_deref().ok_or_else(|| {
            DomainError::business_rule("Lookups are turned off on this server.", "LOOKUPS_OFF")
        })
    }

    async fn track(&self, id: Uuid) -> DomainResult<Track> {
        let track = self.library.track(id).await?;
        track.ok_or_else(|| DomainError::not_found("Track", id))
    }
}

fn query(track: Track) -> RecordingQuery {
    RecordingQuery {
        title: track.title,
        artist: track.tags.artist.or(track.tags.album_artist),
        album: track.tags.album,
        duration_ms: track.properties.duration_ms,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domains::library::testing::{Fixture, person};

    #[tokio::test]
    async fn answers_plainly_when_turned_off() {
        let fixture = Fixture::new();
        let track = fixture.upload(person(), "Song").await;
        let service = LookupService::new(fixture.library.clone(), None);
        let error = service.tags(track.id).await.expect_err("off");
        assert_eq!(error.code(), "LOOKUPS_OFF");
    }
}
