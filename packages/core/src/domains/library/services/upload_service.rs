use std::sync::Arc;

use jiff::Timestamp;
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::domains::library::entities::{AudioFile, Lyrics, Track, TrackPath};
use crate::domains::library::repositories::{LibraryRepository, MusicStore, StagedUpload};
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::types::Actor;

/// How many numbered names are tried before an upload gives up.
const MAX_NUMBERED_NAMES: u32 = 1000;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UploadOutcome {
    pub track: Track,
    /// `false` when the library already had this exact file.
    pub created: bool,
}

/// Adds files from clients to the music folder.
pub struct UploadService {
    library: Arc<dyn LibraryRepository>,
    store: Arc<dyn MusicStore>,
    changes: Arc<Mutex<()>>,
}

impl UploadService {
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

    /// Opens an upload to write the received bytes to; [`Self::finish`] adds it.
    pub async fn start(&self) -> DomainResult<Box<dyn StagedUpload>> {
        self.store.stage().await
    }

    /// Files the upload under its tags. `file_name` titles a file without a title tag.
    pub async fn finish(
        &self,
        actor: Actor,
        mut upload: Box<dyn StagedUpload>,
        file_name: &str,
    ) -> DomainResult<UploadOutcome> {
        let file = upload.read().await?;
        let _change = self.changes.lock().await;
        if let Some(track) = self.duplicate(&file, upload.as_mut()).await? {
            return Ok(UploadOutcome {
                track,
                created: false,
            });
        }

        let title = match &file.tags.title {
            Some(title) => title.clone(),
            None => stem(file_name).to_owned(),
        };
        let path = self.place(&file, &title, upload.as_mut()).await?;
        // Moving a file can change its time, and the next scan compares it.
        let stored = self.store.read(&path).await?;
        let track = Track::indexed(
            Uuid::now_v7(),
            path.clone(),
            stored,
            Timestamp::now(),
            Some(actor.user_id),
        );
        match self.library.save(&track).await {
            Ok(track) => {
                let text = self.store.read_lyrics(&path).await?;
                if let Some(lyrics) = text.and_then(|text| Lyrics::parse(&text).ok()) {
                    let saved = self.library.save_lyrics(track.id, Some(&lyrics), None);
                    saved.await?;
                }
                Ok(UploadOutcome {
                    track,
                    created: true,
                })
            }
            Err(error) => {
                // Without the index entry the client retries, so the file must not stay.
                self.store.delete(&path).await?;
                Err(error)
            }
        }
    }

    async fn duplicate(
        &self,
        file: &AudioFile,
        upload: &mut dyn StagedUpload,
    ) -> DomainResult<Option<Track>> {
        for known in self.library.files_like(&file.fingerprint).await? {
            if !known.missing && upload.matches(&known.path).await? {
                return self.library.track(known.id).await;
            }
        }
        Ok(None)
    }

    async fn place(
        &self,
        file: &AudioFile,
        title: &str,
        upload: &mut dyn StagedUpload,
    ) -> DomainResult<TrackPath> {
        let standard = TrackPath::standard(&file.tags, title, file.properties.format);
        if upload.place(&standard).await? {
            return Ok(standard);
        }
        for number in 2..=MAX_NUMBERED_NAMES {
            let path = standard.numbered(number);
            if upload.place(&path).await? {
                return Ok(path);
            }
        }
        Err(DomainError::business_rule(
            "Too many files share this name.",
            "NAME_TAKEN",
        ))
    }
}

fn stem(file_name: &str) -> &str {
    let name = file_name.rsplit(['/', '\\']).next().unwrap_or_default();
    let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem).trim();
    if stem.is_empty() { "Untitled" } else { stem }
}

#[cfg(test)]
mod tests {
    use crate::domains::library::testing::{Fixture, audio, person};

    #[tokio::test]
    async fn files_an_upload_under_its_tags() {
        let fixture = Fixture::new();
        let actor = person();
        let track = fixture.upload(actor, "Song").await;
        assert_eq!(track.path.as_str(), "Artist/Album/Song.mp3");
        assert_eq!(track.uploaded_by, Some(actor.user_id));
    }

    #[tokio::test]
    async fn the_same_file_twice_is_one_track() {
        let fixture = Fixture::new();
        let first = fixture.upload(person(), "Song").await;
        let again = fixture
            .upload_file(person(), "Song", "same.mp3")
            .await
            .expect("uploaded");
        assert!(!again.created);
        assert_eq!(again.track.id, first.id);
        assert_eq!(fixture.store.paths().len(), 1);
    }

    #[tokio::test]
    async fn another_file_with_the_same_name_gets_a_number() {
        let fixture = Fixture::new();
        fixture.upload(person(), "Song").await;
        fixture.store.put("Artist/Album/Other.mp3", audio("Other"));
        // The tags say "Song" too, and the content differs.
        let mut remix = audio("Song");
        remix.fingerprint = "remix".to_owned();
        let outcome = fixture
            .upload_audio(person(), remix, "remix.mp3")
            .await
            .expect("uploaded");
        assert!(outcome.created);
        assert_eq!(outcome.track.path.as_str(), "Artist/Album/Song (2).mp3");
    }

    #[tokio::test]
    async fn an_untagged_file_takes_its_name() {
        let fixture = Fixture::new();
        let mut file = audio("ignored");
        file.tags = crate::TrackTags::default();
        let outcome = fixture
            .upload_audio(person(), file, "C:\\Music\\My demo.mp3")
            .await
            .expect("uploaded");
        assert_eq!(outcome.track.title, "My demo");
        assert_eq!(
            outcome.track.path.as_str(),
            "Unknown Artist/Unknown Album/My demo.mp3"
        );
    }

    #[tokio::test]
    async fn a_failed_save_leaves_no_file() {
        let fixture = Fixture::new();
        fixture.library.fail_saves();
        assert!(
            fixture
                .upload_file(person(), "Song", "song.mp3")
                .await
                .is_err()
        );
        assert!(fixture.store.paths().is_empty());
    }
}
