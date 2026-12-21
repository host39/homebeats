use std::sync::Arc;

use tokio::sync::Mutex;
use uuid::Uuid;

use crate::domains::library::entities::{Artwork, AudioFile, MAX_ARTWORK_BYTES, TagChanges, Track};
use crate::domains::library::repositories::{LibraryRepository, MusicStore, TrackQuery};
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::types::{Actor, PaginationOptions};

/// Tracks one request may edit. Every edit rewrites a file.
pub const MAX_EDITED_TRACKS: usize = 100;

/// A track whose file refused the change.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FailedEdit {
    pub track_id: Uuid,
    pub message: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct EditOutcome {
    pub tracks: Vec<Track>,
    pub failed: Vec<FailedEdit>,
}

enum Edit {
    Tags(TagChanges),
    Artwork(Option<Artwork>),
}

/// Changes tags and artwork inside the music files, where every other player sees them too.
pub struct EditService {
    library: Arc<dyn LibraryRepository>,
    store: Arc<dyn MusicStore>,
    changes: Arc<Mutex<()>>,
}

impl EditService {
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

    /// Makes the same changes to every track. Nothing changes unless `actor` may edit them all.
    pub async fn edit_tags(
        &self,
        actor: Actor,
        ids: &[Uuid],
        changes: TagChanges,
    ) -> DomainResult<EditOutcome> {
        let changes = changes.checked()?;
        self.edit(actor, ids, &Edit::Tags(changes)).await
    }

    /// Replaces the cover in the tracks' files, or removes it.
    pub async fn set_artwork(
        &self,
        actor: Actor,
        ids: &[Uuid],
        artwork: Option<Artwork>,
    ) -> DomainResult<EditOutcome> {
        let too_large = |artwork: &Artwork| artwork.bytes().len() > MAX_ARTWORK_BYTES;
        if artwork.as_ref().is_some_and(too_large) {
            return Err(DomainError::validation("Artwork can have up to 5 MB."));
        }
        self.edit(actor, ids, &Edit::Artwork(artwork)).await
    }

    pub async fn set_album_artwork(
        &self,
        actor: Actor,
        album_id: Uuid,
        artwork: Option<Artwork>,
    ) -> DomainResult<EditOutcome> {
        let tracks = self.album_tracks(album_id).await?;
        let ids: Vec<Uuid> = tracks.iter().map(|track| track.id).collect();
        self.set_artwork(actor, &ids, artwork).await
    }

    /// The cover in the track's file, or else the image in its folder.
    pub async fn artwork(&self, id: Uuid) -> DomainResult<Option<Artwork>> {
        let track = self.track(id).await?;
        self.store.read_artwork(&track.path).await
    }

    /// The first cover among the album's tracks.
    pub async fn album_artwork(&self, album_id: Uuid) -> DomainResult<Option<Artwork>> {
        for track in self.album_tracks(album_id).await? {
            if let Some(artwork) = self.store.read_artwork(&track.path).await? {
                return Ok(Some(artwork));
            }
        }
        Ok(None)
    }

    async fn album_tracks(&self, album_id: Uuid) -> DomainResult<Vec<Track>> {
        let query = TrackQuery {
            album_id: Some(album_id),
            page: PaginationOptions {
                // One more than an edit takes, so that a larger album is refused, not cut short.
                limit: MAX_EDITED_TRACKS as u32 + 1,
                offset: 0,
            },
            ..TrackQuery::default()
        };
        let tracks = self.library.tracks(&query).await?.items;
        if tracks.is_empty() {
            return Err(DomainError::not_found("Album", album_id));
        }
        Ok(tracks)
    }

    async fn track(&self, id: Uuid) -> DomainResult<Track> {
        let track = self.library.track(id).await?;
        track.ok_or_else(|| DomainError::not_found("Track", id))
    }

    async fn edit(&self, actor: Actor, ids: &[Uuid], edit: &Edit) -> DomainResult<EditOutcome> {
        if ids.is_empty() || ids.len() > MAX_EDITED_TRACKS {
            let message = format!("Edit 1 to {MAX_EDITED_TRACKS} tracks at once.");
            return Err(DomainError::validation(message).with_field("trackIds"));
        }
        let _change = self.changes.lock().await;
        let mut tracks: Vec<Track> = Vec::with_capacity(ids.len());
        for id in ids {
            if tracks.iter().any(|track| track.id == *id) {
                continue;
            }
            let track = self.track(*id).await?;
            if !track.changeable_by(actor) {
                return Err(DomainError::forbidden(
                    "Only a manager or the person who uploaded a track can edit it.",
                ));
            }
            tracks.push(track);
        }

        let mut outcome = EditOutcome::default();
        for track in tracks {
            match self.write(&track, edit).await {
                Ok(file) => {
                    let track = Track::indexed(
                        track.id,
                        track.path,
                        file,
                        track.added_at,
                        track.uploaded_by,
                    );
                    outcome.tracks.push(self.library.save(&track).await?);
                }
                Err(error @ DomainError::Internal { .. }) => return Err(error),
                Err(error) => outcome.failed.push(FailedEdit {
                    track_id: track.id,
                    message: error.to_string(),
                }),
            }
        }
        Ok(outcome)
    }

    async fn write(&self, track: &Track, edit: &Edit) -> DomainResult<AudioFile> {
        match edit {
            Edit::Tags(changes) => self.store.write_tags(&track.path, changes).await,
            Edit::Artwork(artwork) => {
                self.store
                    .write_artwork(&track.path, artwork.as_ref())
                    .await
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domains::library::testing::{Fixture, manager, person};

    fn retitled(title: &str) -> TagChanges {
        TagChanges {
            title: Some(Some(title.to_owned())),
            ..TagChanges::default()
        }
    }

    #[tokio::test]
    async fn edits_files_and_index_together() {
        let fixture = Fixture::new();
        let uploader = person();
        let track = fixture.upload(uploader, "Old").await;
        let edits = fixture.edit_service();
        let outcome = edits
            .edit_tags(uploader, &[track.id, track.id], retitled("New"))
            .await
            .expect("edited");
        assert_eq!(outcome.tracks.len(), 1, "a track named twice is one edit");
        assert_eq!(outcome.tracks[0].title, "New");
        assert_eq!(outcome.tracks[0].uploaded_by, Some(uploader.user_id));
        assert_eq!(outcome.tracks[0].path, track.path, "the file stays put");

        let report = fixture.scan_service().scan().await.expect("scanned");
        assert_eq!(report, Some(crate::ScanReport::default()), "nothing to do");
    }

    #[tokio::test]
    async fn one_foreign_track_stops_the_whole_edit() {
        let fixture = Fixture::new();
        let uploader = person();
        let own = fixture.upload(uploader, "Own").await;
        let other = fixture.upload(person(), "Other").await;
        let edits = fixture.edit_service();
        let ids = [own.id, other.id];
        let error = edits
            .edit_tags(uploader, &ids, retitled("New"))
            .await
            .expect_err("not theirs");
        assert_eq!(error.code(), "FORBIDDEN");
        let kept = edits.track(own.id).await.expect("read");
        assert_eq!(kept.title, "Own");
        let outcome = edits
            .edit_tags(manager(), &ids, retitled("New"))
            .await
            .expect("a manager edits both");
        assert_eq!(outcome.tracks.len(), 2);
    }

    #[tokio::test]
    async fn refuses_a_cover_that_is_too_large() {
        let fixture = Fixture::new();
        let track = fixture.upload(manager(), "Song").await;
        let mut bytes = vec![0xff; MAX_ARTWORK_BYTES + 1];
        bytes[1] = 0xd8;
        let artwork = Artwork::new(bytes).expect("a JPEG");
        let edits = fixture.edit_service();
        let result = edits
            .set_artwork(manager(), &[track.id], Some(artwork))
            .await;
        assert_eq!(result.expect_err("too large").code(), "VALIDATION_ERROR");
    }

    #[tokio::test]
    async fn a_file_that_refuses_is_reported() {
        let fixture = Fixture::new();
        let first = fixture.upload(manager(), "First").await;
        let second = fixture.upload(manager(), "Second").await;
        fixture.store.put_unreadable(first.path.as_str());
        let outcome = fixture
            .edit_service()
            .edit_tags(manager(), &[first.id, second.id], retitled("New"))
            .await
            .expect("answered");
        assert_eq!(outcome.failed[0].track_id, first.id);
        assert_eq!(outcome.tracks[0].id, second.id);
    }
}
