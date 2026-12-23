use std::sync::Arc;

use tokio::sync::Mutex;
use uuid::Uuid;

use crate::domains::library::entities::{
    Album, Artist, ChangeCursor, Folder, Genre, LibraryChanges, LibrarySummary, LyricsMatch, Track,
    TrackPath, fold, search_terms,
};
use crate::domains::library::repositories::{
    AlbumQuery, ArtistQuery, LibraryRepository, MusicStore, TrackQuery, TrackSort,
};
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::types::{Actor, PaginatedResult, PaginationOptions};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SearchResults {
    pub artists: Vec<Artist>,
    pub albums: Vec<Album>,
    pub tracks: Vec<Track>,
    pub folders: Vec<Folder>,
    pub lyrics: Vec<LyricsMatch>,
}

/// Browsing, searching, and deleting. Every signed-in account sees the whole library.
pub struct LibraryService {
    library: Arc<dyn LibraryRepository>,
    store: Arc<dyn MusicStore>,
    /// Held while a file and its index entry change together.
    changes: Arc<Mutex<()>>,
}

impl LibraryService {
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

    pub async fn summary(&self) -> DomainResult<LibrarySummary> {
        self.library.summary().await
    }

    pub async fn artists(&self, query: &ArtistQuery) -> DomainResult<PaginatedResult<Artist>> {
        self.library.artists(query).await
    }

    pub async fn artist(&self, id: Uuid) -> DomainResult<Artist> {
        let artist = self.library.artist(id).await?;
        artist.ok_or_else(|| DomainError::not_found("Artist", id))
    }

    pub async fn albums(&self, query: &AlbumQuery) -> DomainResult<PaginatedResult<Album>> {
        self.library.albums(query).await
    }

    pub async fn album(&self, id: Uuid) -> DomainResult<Album> {
        let album = self.library.album(id).await?;
        album.ok_or_else(|| DomainError::not_found("Album", id))
    }

    pub async fn tracks(&self, query: &TrackQuery) -> DomainResult<PaginatedResult<Track>> {
        self.library.tracks(query).await
    }

    pub async fn track(&self, id: Uuid) -> DomainResult<Track> {
        let track = self.library.track(id).await?;
        track.ok_or_else(|| DomainError::not_found("Track", id))
    }

    pub async fn changes(
        &self,
        since: Option<ChangeCursor>,
        limit: u32,
    ) -> DomainResult<LibraryChanges> {
        self.library.changes(since, limit).await
    }

    pub async fn genres(&self) -> DomainResult<Vec<Genre>> {
        self.library.genres().await
    }

    pub async fn folders(&self, parent: &str) -> DomainResult<Vec<Folder>> {
        if !parent.is_empty() {
            TrackPath::new(parent)?;
        }
        self.library.folders(parent).await
    }

    /// The best matches of each kind for one search box.
    pub async fn search(&self, query: &str, limit: u32) -> DomainResult<SearchResults> {
        let terms = search_terms(query);
        if terms.is_empty() {
            return Err(
                DomainError::validation("Type something to search for.").with_field("query")
            );
        }
        let page = PaginationOptions { limit, offset: 0 };
        let artists = ArtistQuery {
            terms: terms.clone(),
            page,
        };
        let albums = AlbumQuery {
            terms: terms.clone(),
            page,
            ..AlbumQuery::default()
        };
        let tracks = TrackQuery {
            terms: terms.clone(),
            sort: TrackSort::Match,
            page,
            ..TrackQuery::default()
        };
        let phrase = fold(query);
        let (artists, albums, tracks, folders, lyrics) = tokio::try_join!(
            self.library.artists(&artists),
            self.library.albums(&albums),
            self.library.tracks(&tracks),
            self.library.folders_named(&terms, limit),
            self.library.lyrics_with(&phrase, limit)
        )?;
        Ok(SearchResults {
            artists: artists.items,
            albums: albums.items,
            tracks: tracks.items,
            folders,
            lyrics,
        })
    }

    /// Deletes the track and its file.
    pub async fn delete(&self, actor: Actor, id: Uuid) -> DomainResult<()> {
        let _change = self.changes.lock().await;
        let track = self.track(id).await?;
        if !track.changeable_by(actor) {
            return Err(DomainError::forbidden(
                "Only a manager or the person who uploaded a track can delete it.",
            ));
        }
        self.store.delete(&track.path).await?;
        self.library.delete(id).await
    }
}

#[cfg(test)]
mod tests {
    use crate::domains::library::testing::{Fixture, manager, person};

    #[tokio::test]
    async fn only_the_uploader_or_a_manager_deletes_a_track() {
        let fixture = Fixture::new();
        let uploader = person();
        let first = fixture.upload(uploader, "First").await;
        let second = fixture.upload(uploader, "Second").await;
        let service = fixture.library_service();

        let error = service
            .delete(person(), first.id)
            .await
            .expect_err("not theirs");
        assert_eq!(error.code(), "FORBIDDEN");
        service
            .delete(uploader, first.id)
            .await
            .expect("the uploader");
        service
            .delete(manager(), second.id)
            .await
            .expect("a manager");
        assert!(fixture.store.paths().is_empty(), "the files are gone too");
        let error = service.track(first.id).await.expect_err("deleted");
        assert_eq!(error.code(), "ENTITY_NOT_FOUND");
    }

    #[tokio::test]
    async fn search_needs_words() {
        let service = Fixture::new().library_service();
        let error = service.search("  ", 10).await.expect_err("empty");
        assert_eq!(error.code(), "VALIDATION_ERROR");
    }
}
