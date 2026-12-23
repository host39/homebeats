use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex as StateMutex, PoisonError};

use jiff::Timestamp;
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::domains::library::entities::{Lyrics, Track, TrackPath};
use crate::domains::library::repositories::{
    IndexedFile, LibraryRepository, MusicStore, StoredFile,
};
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::types::Actor;

/// What one scan changed.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ScanReport {
    pub added: u64,
    pub updated: u64,
    /// Files whose track kept its id at a new path.
    pub moved: u64,
    pub missing: u64,
    /// Files with a music extension that could not be read.
    pub unreadable: u64,
}

/// The scan that ended last since the server started, and whether one runs now.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ScanStatus {
    pub running: bool,
    pub finished_at: Option<Timestamp>,
    /// Why the last scan failed, for the person who looks after the library.
    pub problem: Option<String>,
    pub report: ScanReport,
}

enum Change {
    None,
    Added,
    Updated,
    Moved,
    Unreadable,
}

/// Brings the index in line with the music folder.
pub struct ScanService {
    library: Arc<dyn LibraryRepository>,
    store: Arc<dyn MusicStore>,
    changes: Arc<Mutex<()>>,
    status: StateMutex<ScanStatus>,
}

impl ScanService {
    pub fn new(
        library: Arc<dyn LibraryRepository>,
        store: Arc<dyn MusicStore>,
        changes: Arc<Mutex<()>>,
    ) -> Self {
        Self {
            library,
            store,
            changes,
            status: StateMutex::default(),
        }
    }

    pub fn status(&self) -> ScanStatus {
        self.status
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Checks that `actor` may start a scan by hand.
    pub fn authorize(actor: Actor) -> DomainResult<()> {
        if actor.manages_library {
            return Ok(());
        }
        Err(DomainError::forbidden(
            "Only a manager can scan the library.",
        ))
    }

    /// Runs one scan. While another one runs this does nothing and returns `None`.
    pub async fn scan(&self) -> DomainResult<Option<ScanReport>> {
        let Some(running) = Running::start(&self.status) else {
            return Ok(None);
        };
        let result = self.compare().await;
        running.finish(&result);
        result.map(Some)
    }

    async fn compare(&self) -> DomainResult<ScanReport> {
        let files = self.store.list().await?;
        let index = self.library.files().await?;
        if files.is_empty() && index.iter().any(|known| !known.missing) {
            // An unmounted disk looks like an empty folder.
            return Err(DomainError::business_rule(
                "The music folder is empty. Check that its disk is mounted.",
                "MUSIC_FOLDER_EMPTY",
            ));
        }

        let present: HashSet<&TrackPath> = files.iter().map(|file| &file.path).collect();
        let mut known: HashMap<&TrackPath, &IndexedFile> = HashMap::new();
        let mut gone: HashMap<&str, Vec<&IndexedFile>> = HashMap::new();
        for entry in &index {
            if present.contains(&entry.path) {
                known.insert(&entry.path, entry);
            } else {
                gone.entry(&entry.fingerprint).or_default().push(entry);
            }
        }

        let mut report = ScanReport::default();
        for file in &files {
            if known
                .get(&file.path)
                .is_some_and(|entry| unchanged(entry, file))
            {
                continue;
            }
            match self.update(file, &mut gone).await? {
                Change::None => {}
                Change::Added => report.added += 1,
                Change::Updated => report.updated += 1,
                Change::Moved => report.moved += 1,
                Change::Unreadable => report.unreadable += 1,
            }
        }
        for entry in gone.into_values().flatten().filter(|entry| !entry.missing) {
            report.missing += u64::from(self.lose(entry).await?);
        }
        Ok(report)
    }

    /// Reads one new or changed file into the index. An upload may have added it since the
    /// folder was listed, so the entry is read again under the lock.
    async fn update(
        &self,
        file: &StoredFile,
        gone: &mut HashMap<&str, Vec<&IndexedFile>>,
    ) -> DomainResult<Change> {
        let _change = self.changes.lock().await;
        let entry = self.library.file(&file.path).await?;
        if entry.as_ref().is_some_and(|entry| unchanged(entry, file)) {
            return Ok(Change::None);
        }
        if let Some(entry) = &entry
            && same_audio(entry, file)
        {
            self.index_lyrics(entry.id, file).await?;
            return Ok(Change::Updated);
        }
        let audio = match self.store.read(&file.path).await {
            Ok(audio) => audio,
            Err(DomainError::Validation { .. }) => return Ok(Change::Unreadable),
            Err(error) => {
                if self.store.exists(&file.path).await? {
                    return Err(error);
                }
                return Ok(Change::None);
            }
        };

        let (change, id, added_at, uploaded_by) = if let Some(entry) = entry {
            (Change::Updated, entry.id, entry.added_at, entry.uploaded_by)
        } else if let Some(entry) = gone.get_mut(audio.fingerprint.as_str()).and_then(Vec::pop) {
            (Change::Moved, entry.id, entry.added_at, entry.uploaded_by)
        } else {
            (Change::Added, Uuid::now_v7(), Timestamp::now(), None)
        };
        let track = Track::indexed(id, file.path.clone(), audio, added_at, uploaded_by);
        self.library.save(&track).await?;
        self.index_lyrics(id, file).await?;
        Ok(change)
    }

    async fn index_lyrics(&self, id: Uuid, file: &StoredFile) -> DomainResult<()> {
        let text = self.store.read_lyrics(&file.path).await?;
        let lyrics = text.and_then(|text| Lyrics::parse(&text).ok());
        self.library
            .save_lyrics(id, lyrics.as_ref(), file.lyrics_modified_at)
            .await
    }

    /// Marks a track whose file is gone, unless the file came back or moved meanwhile.
    async fn lose(&self, entry: &IndexedFile) -> DomainResult<bool> {
        let _change = self.changes.lock().await;
        let current = self.library.file(&entry.path).await?;
        if current.is_none_or(|current| current.id != entry.id)
            || self.store.exists(&entry.path).await?
        {
            return Ok(false);
        }
        self.library.mark_missing(entry.id).await?;
        Ok(true)
    }
}

fn unchanged(entry: &IndexedFile, file: &StoredFile) -> bool {
    same_audio(entry, file) && entry.lyrics_modified_at == file.lyrics_modified_at
}

fn same_audio(entry: &IndexedFile, file: &StoredFile) -> bool {
    !entry.missing && entry.size == file.size && entry.modified_at == file.modified_at
}

/// Marks the scan as running until dropped, also when it fails or is cancelled.
struct Running<'a>(&'a StateMutex<ScanStatus>);

impl<'a> Running<'a> {
    fn start(status: &'a StateMutex<ScanStatus>) -> Option<Self> {
        let mut current = status.lock().unwrap_or_else(PoisonError::into_inner);
        if current.running {
            return None;
        }
        current.running = true;
        Some(Self(status))
    }

    fn finish(self, result: &DomainResult<ScanReport>) {
        let mut current = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        current.finished_at = Some(Timestamp::now());
        current.report = result.as_ref().copied().unwrap_or_default();
        current.problem = result.as_ref().err().map(|error| match error {
            DomainError::Internal { .. } => {
                "The scan failed. The server log has details.".to_owned()
            }
            other => other.to_string(),
        });
    }
}

impl Drop for Running<'_> {
    fn drop(&mut self) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .running = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domains::library::testing::{Fixture, audio, manager, person};

    #[tokio::test]
    async fn indexes_new_changed_and_missing_files() {
        let fixture = Fixture::new();
        let scans = fixture.scan_service();
        fixture.store.put("a.mp3", audio("One"));
        fixture.store.put("b.mp3", audio("Two"));
        let report = scans.scan().await.expect("scanned").expect("ran");
        assert_eq!(
            report,
            ScanReport {
                added: 2,
                ..ScanReport::default()
            }
        );

        let mut changed = audio("One, remastered");
        changed.size += 1;
        fixture.store.put("a.mp3", changed);
        fixture.store.remove("b.mp3");
        let report = scans.scan().await.expect("scanned").expect("ran");
        assert_eq!(
            report,
            ScanReport {
                updated: 1,
                missing: 1,
                ..ScanReport::default()
            }
        );
        let report = scans.scan().await.expect("scanned").expect("ran");
        assert_eq!(report, ScanReport::default(), "nothing changed since");
        assert!(!scans.status().running);
        assert!(scans.status().finished_at.is_some());
    }

    #[tokio::test]
    async fn a_new_lyrics_file_is_read_once() {
        let fixture = Fixture::new();
        let scans = fixture.scan_service();
        fixture.store.put("a.mp3", audio("One"));
        scans.scan().await.expect("scanned");
        fixture.store.put_lyrics("a.mp3", "[00:01]La la");
        let report = scans.scan().await.expect("scanned").expect("ran");
        assert_eq!(report.updated, 1);
        assert_eq!(fixture.library.words(), ["La la"]);
        let report = scans.scan().await.expect("scanned").expect("ran");
        assert_eq!(report, ScanReport::default());
    }

    #[tokio::test]
    async fn a_moved_file_keeps_its_track() {
        let fixture = Fixture::new();
        let track = fixture.upload(person(), "Song").await;
        fixture.store.remove(track.path.as_str());
        fixture.store.put("Elsewhere/song.mp3", audio("Song"));
        let report = fixture
            .scan_service()
            .scan()
            .await
            .expect("scanned")
            .expect("ran");
        assert_eq!(
            report,
            ScanReport {
                moved: 1,
                ..ScanReport::default()
            }
        );
        let moved = fixture
            .library_service()
            .track(track.id)
            .await
            .expect("same id");
        assert_eq!(moved.path.as_str(), "Elsewhere/song.mp3");
        assert_eq!(moved.uploaded_by, track.uploaded_by);
    }

    #[tokio::test]
    async fn a_returning_file_keeps_its_track() {
        let fixture = Fixture::new();
        let scans = fixture.scan_service();
        let track = fixture.upload(person(), "Song").await;
        fixture.store.put("other.mp3", audio("Other"));
        fixture.store.remove(track.path.as_str());
        scans.scan().await.expect("scanned");
        assert!(fixture.library_service().track(track.id).await.is_err());
        fixture.store.put(track.path.as_str(), audio("Song"));
        scans.scan().await.expect("scanned");
        assert!(fixture.library_service().track(track.id).await.is_ok());
    }

    #[tokio::test]
    async fn an_unmounted_disk_loses_nothing() {
        let fixture = Fixture::new();
        let track = fixture.upload(person(), "Song").await;
        fixture.store.remove(track.path.as_str());
        let scans = fixture.scan_service();
        let error = scans.scan().await.expect_err("empty folder");
        assert_eq!(error.code(), "MUSIC_FOLDER_EMPTY");
        assert_eq!(scans.status().problem, Some(error.to_string()));
        assert!(fixture.library_service().track(track.id).await.is_ok());
    }

    #[tokio::test]
    async fn unreadable_files_are_counted_and_skipped() {
        let fixture = Fixture::new();
        fixture.store.put("good.mp3", audio("Good"));
        fixture.store.put_unreadable("bad.mp3");
        let report = fixture
            .scan_service()
            .scan()
            .await
            .expect("scanned")
            .expect("ran");
        assert_eq!(
            report,
            ScanReport {
                added: 1,
                unreadable: 1,
                ..ScanReport::default()
            }
        );
    }

    #[test]
    fn only_managers_start_scans() {
        assert!(ScanService::authorize(manager()).is_ok());
        assert!(ScanService::authorize(person()).is_err());
    }
}
