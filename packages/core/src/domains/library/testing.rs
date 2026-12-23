//! In-memory library and music folder for service tests.

use std::collections::{BTreeMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex as StateMutex};

use async_trait::async_trait;
use jiff::Timestamp;
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::domains::library::{
    Album, AlbumQuery, Artist, ArtistQuery, Artwork, AudioFile, AudioFormat, AudioProperties,
    ChangeCursor, EditService, Folder, Genre, IndexedFile, LibraryChanges, LibraryRepository,
    LibraryService, LibrarySummary, Lyrics, LyricsMatch, MusicStore, ScanService, StagedUpload,
    StoredFile, TagChanges, Track, TrackPath, TrackQuery, TrackTags, UploadOutcome, UploadService,
};
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::types::{Actor, PaginatedResult, UserId};

pub fn person() -> Actor {
    Actor {
        user_id: UserId(Uuid::now_v7()),
        manages_library: false,
    }
}

pub fn manager() -> Actor {
    Actor {
        manages_library: true,
        ..person()
    }
}

/// A file titled `title`, with content of its own.
pub fn audio(title: &str) -> AudioFile {
    AudioFile {
        tags: TrackTags {
            title: Some(title.to_owned()),
            artist: Some("Artist".to_owned()),
            album: Some("Album".to_owned()),
            ..TrackTags::default()
        },
        properties: AudioProperties {
            format: AudioFormat::Mp3,
            duration_ms: 1000,
            bitrate_kbps: None,
            sample_rate: None,
            channels: None,
            bit_depth: None,
        },
        fingerprint: title.to_owned(),
        size: 100,
        modified_at: Timestamp::UNIX_EPOCH,
    }
}

/// `None` stands for a file that is no readable music.
type Files = Arc<StateMutex<BTreeMap<String, Option<AudioFile>>>>;

#[derive(Default)]
pub struct MemoryStore {
    files: Files,
    lyrics: StateMutex<BTreeMap<String, String>>,
}

impl MemoryStore {
    pub fn put(&self, path: &str, file: AudioFile) {
        self.files
            .lock()
            .unwrap()
            .insert(path.to_owned(), Some(file));
    }

    pub fn put_unreadable(&self, path: &str) {
        self.files.lock().unwrap().insert(path.to_owned(), None);
    }

    pub fn put_lyrics(&self, path: &str, text: &str) {
        let mut lyrics = self.lyrics.lock().unwrap();
        lyrics.insert(path.to_owned(), text.to_owned());
    }

    pub fn remove(&self, path: &str) {
        self.files.lock().unwrap().remove(path);
    }

    pub fn paths(&self) -> Vec<String> {
        self.files.lock().unwrap().keys().cloned().collect()
    }
}

#[async_trait]
impl MusicStore for MemoryStore {
    async fn list(&self) -> DomainResult<Vec<StoredFile>> {
        let files = self.files.lock().unwrap();
        let lyrics = self.lyrics.lock().unwrap();
        files
            .iter()
            .map(|(path, file)| {
                Ok(StoredFile {
                    path: TrackPath::new(path)?,
                    size: file.as_ref().map_or(0, |file| file.size),
                    modified_at: Timestamp::UNIX_EPOCH,
                    lyrics_modified_at: lyrics.get(path).map(|_| Timestamp::UNIX_EPOCH),
                })
            })
            .collect()
    }

    async fn read(&self, path: &TrackPath) -> DomainResult<AudioFile> {
        match self.files.lock().unwrap().get(path.as_str()) {
            Some(Some(file)) => Ok(file.clone()),
            Some(None) => Err(DomainError::validation("This is no readable music.")),
            None => Err(DomainError::internal("testing.file.missing", "missing")),
        }
    }

    async fn exists(&self, path: &TrackPath) -> DomainResult<bool> {
        Ok(self.files.lock().unwrap().contains_key(path.as_str()))
    }

    async fn delete(&self, path: &TrackPath) -> DomainResult<()> {
        self.remove(path.as_str());
        Ok(())
    }

    async fn read_lyrics(&self, path: &TrackPath) -> DomainResult<Option<String>> {
        Ok(self.lyrics.lock().unwrap().get(path.as_str()).cloned())
    }

    async fn write_lyrics(&self, _path: &TrackPath, _text: &str) -> DomainResult<()> {
        Ok(())
    }

    async fn delete_lyrics(&self, _path: &TrackPath) -> DomainResult<()> {
        Ok(())
    }

    async fn write_tags(&self, path: &TrackPath, changes: &TagChanges) -> DomainResult<AudioFile> {
        let mut file = self.read(path).await?;
        file.tags = changes.apply(file.tags);
        self.put(path.as_str(), file.clone());
        Ok(file)
    }

    async fn read_artwork(&self, _path: &TrackPath) -> DomainResult<Option<Artwork>> {
        Ok(None)
    }

    async fn write_artwork(
        &self,
        path: &TrackPath,
        _artwork: Option<&Artwork>,
    ) -> DomainResult<AudioFile> {
        self.read(path).await
    }

    async fn stage(&self) -> DomainResult<Box<dyn StagedUpload>> {
        Ok(Box::new(MemoryUpload {
            file: audio("Staged"),
            files: Arc::clone(&self.files),
        }))
    }
}

struct MemoryUpload {
    file: AudioFile,
    files: Files,
}

#[async_trait]
impl StagedUpload for MemoryUpload {
    async fn write(&mut self, _chunk: &[u8]) -> DomainResult<()> {
        Ok(())
    }

    async fn read(&mut self) -> DomainResult<AudioFile> {
        Ok(self.file.clone())
    }

    async fn matches(&mut self, path: &TrackPath) -> DomainResult<bool> {
        Ok(self.files.lock().unwrap().get(path.as_str()) == Some(&Some(self.file.clone())))
    }

    async fn place(&mut self, path: &TrackPath) -> DomainResult<bool> {
        let mut files = self.files.lock().unwrap();
        if files.contains_key(path.as_str()) {
            return Ok(false);
        }
        files.insert(path.as_str().to_owned(), Some(self.file.clone()));
        Ok(true)
    }
}

#[derive(Default)]
pub struct MemoryLibrary {
    tracks: StateMutex<BTreeMap<Uuid, (Track, bool)>>,
    lyrics: StateMutex<BTreeMap<Uuid, (String, Option<Timestamp>)>>,
    saves_fail: AtomicBool,
}

impl MemoryLibrary {
    pub fn fail_saves(&self) {
        self.saves_fail.store(true, Ordering::Relaxed);
    }

    pub fn words(&self) -> Vec<String> {
        let lyrics = self.lyrics.lock().unwrap();
        lyrics.values().map(|(words, _)| words.clone()).collect()
    }

    fn indexed(&self, keep: impl Fn(&Track) -> bool) -> Vec<IndexedFile> {
        let tracks = self.tracks.lock().unwrap();
        let lyrics = self.lyrics.lock().unwrap();
        tracks
            .values()
            .filter(|(track, _)| keep(track))
            .map(|(track, missing)| IndexedFile {
                id: track.id,
                path: track.path.clone(),
                size: track.size,
                modified_at: track.modified_at,
                lyrics_modified_at: lyrics.get(&track.id).and_then(|(_, time)| *time),
                fingerprint: track.fingerprint.clone(),
                added_at: track.added_at,
                uploaded_by: track.uploaded_by,
                missing: *missing,
            })
            .collect()
    }
}

fn nothing<T>() -> DomainResult<PaginatedResult<T>> {
    Ok(PaginatedResult {
        items: Vec::new(),
        total: 0,
    })
}

#[async_trait]
impl LibraryRepository for MemoryLibrary {
    async fn summary(&self) -> DomainResult<LibrarySummary> {
        Ok(LibrarySummary::default())
    }

    async fn artists(&self, _query: &ArtistQuery) -> DomainResult<PaginatedResult<Artist>> {
        nothing()
    }

    async fn artist(&self, _id: Uuid) -> DomainResult<Option<Artist>> {
        Ok(None)
    }

    async fn albums(&self, _query: &AlbumQuery) -> DomainResult<PaginatedResult<Album>> {
        nothing()
    }

    async fn album(&self, _id: Uuid) -> DomainResult<Option<Album>> {
        Ok(None)
    }

    async fn tracks(&self, _query: &TrackQuery) -> DomainResult<PaginatedResult<Track>> {
        nothing()
    }

    async fn track(&self, id: Uuid) -> DomainResult<Option<Track>> {
        let tracks = self.tracks.lock().unwrap();
        Ok(tracks
            .get(&id)
            .filter(|(_, missing)| !missing)
            .map(|(track, _)| track.clone()))
    }

    async fn known_tracks(&self, ids: &[Uuid]) -> DomainResult<HashSet<Uuid>> {
        let tracks = self.tracks.lock().unwrap();
        Ok(ids
            .iter()
            .copied()
            .filter(|id| tracks.contains_key(id))
            .collect())
    }

    async fn changes(
        &self,
        _since: Option<ChangeCursor>,
        _limit: u32,
    ) -> DomainResult<LibraryChanges> {
        let cursor = ChangeCursor {
            index_id: Uuid::nil(),
            revision: 0,
        };
        Ok(LibraryChanges {
            tracks: Vec::new(),
            removed: Vec::new(),
            cursor,
            more: false,
            from_start: true,
        })
    }

    async fn genres(&self) -> DomainResult<Vec<Genre>> {
        Ok(Vec::new())
    }

    async fn folders(&self, _parent: &str) -> DomainResult<Vec<Folder>> {
        Ok(Vec::new())
    }

    async fn folders_named(&self, _terms: &[String], _limit: u32) -> DomainResult<Vec<Folder>> {
        Ok(Vec::new())
    }

    async fn lyrics_with(&self, _phrase: &str, _limit: u32) -> DomainResult<Vec<LyricsMatch>> {
        Ok(Vec::new())
    }

    async fn files(&self) -> DomainResult<Vec<IndexedFile>> {
        Ok(self.indexed(|_| true))
    }

    async fn file(&self, path: &TrackPath) -> DomainResult<Option<IndexedFile>> {
        Ok(self.indexed(|track| track.path == *path).pop())
    }

    async fn files_like(&self, fingerprint: &str) -> DomainResult<Vec<IndexedFile>> {
        Ok(self.indexed(|track| track.fingerprint == fingerprint))
    }

    async fn save(&self, track: &Track) -> DomainResult<Track> {
        if self.saves_fail.load(Ordering::Relaxed) {
            return Err(DomainError::internal("testing.save.failed", "failed"));
        }
        let mut tracks = self.tracks.lock().unwrap();
        tracks.insert(track.id, (track.clone(), false));
        Ok(track.clone())
    }

    async fn save_lyrics(
        &self,
        id: Uuid,
        lyrics: Option<&Lyrics>,
        modified_at: Option<Timestamp>,
    ) -> DomainResult<()> {
        let words = lyrics.map(Lyrics::words).unwrap_or_default();
        self.lyrics.lock().unwrap().insert(id, (words, modified_at));
        Ok(())
    }

    async fn mark_missing(&self, id: Uuid) -> DomainResult<()> {
        if let Some((_, missing)) = self.tracks.lock().unwrap().get_mut(&id) {
            *missing = true;
        }
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> DomainResult<()> {
        self.tracks.lock().unwrap().remove(&id);
        Ok(())
    }
}

#[derive(Default)]
pub struct Fixture {
    pub library: Arc<MemoryLibrary>,
    pub store: Arc<MemoryStore>,
    changes: Arc<Mutex<()>>,
}

impl Fixture {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn library_service(&self) -> LibraryService {
        LibraryService::new(
            self.library.clone(),
            self.store.clone(),
            self.changes.clone(),
        )
    }

    pub fn edit_service(&self) -> EditService {
        EditService::new(
            self.library.clone(),
            self.store.clone(),
            self.changes.clone(),
        )
    }

    pub fn scan_service(&self) -> ScanService {
        ScanService::new(
            self.library.clone(),
            self.store.clone(),
            self.changes.clone(),
        )
    }

    pub fn upload_service(&self) -> UploadService {
        UploadService::new(
            self.library.clone(),
            self.store.clone(),
            self.changes.clone(),
        )
    }

    pub async fn upload(&self, actor: Actor, title: &str) -> Track {
        let outcome = self.upload_file(actor, title, "file.mp3").await;
        outcome.expect("uploaded").track
    }

    pub async fn upload_file(
        &self,
        actor: Actor,
        title: &str,
        file_name: &str,
    ) -> DomainResult<UploadOutcome> {
        self.upload_audio(actor, audio(title), file_name).await
    }

    pub async fn upload_audio(
        &self,
        actor: Actor,
        file: AudioFile,
        file_name: &str,
    ) -> DomainResult<UploadOutcome> {
        let uploads = self.upload_service();
        let upload = MemoryUpload {
            file,
            files: Arc::clone(&self.store.files),
        };
        uploads.finish(actor, Box::new(upload), file_name).await
    }
}
