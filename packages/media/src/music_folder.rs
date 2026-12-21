use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use async_trait::async_trait;
use homebeats_core::{
    AudioFile, AudioFormat, DomainError, DomainResult, MusicStore, StagedUpload, StoredFile,
    TrackPath,
};
use uuid::Uuid;

use crate::upload::FolderUpload;
use crate::{blocking, tags};

/// Uploads arrive here, on the same disk as the music so that placing one is a rename. The
/// leading dot keeps the folder out of scans.
const STAGING_FOLDER: &str = ".homebeats/uploads";

#[derive(Clone, Debug)]
pub struct MusicFolder {
    root: PathBuf,
}

impl MusicFolder {
    /// Opens the folder, creating it when missing, and clears uploads a stopped server left.
    pub fn open(root: &Path) -> io::Result<Self> {
        fs::create_dir_all(root)?;
        let root = root.canonicalize()?;
        let staging = root.join(STAGING_FOLDER);
        match fs::remove_dir_all(&staging) {
            Ok(()) => {}
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        fs::create_dir_all(&staging)?;
        Ok(Self { root })
    }

    /// Where a track's file is on this server.
    pub fn locate(&self, path: &TrackPath) -> PathBuf {
        self.root.join(path.as_str())
    }
}

#[async_trait]
impl MusicStore for MusicFolder {
    async fn list(&self) -> DomainResult<Vec<StoredFile>> {
        let root = self.root.clone();
        blocking(move || {
            list(&root).map_err(|error| DomainError::internal("media.folder.list.failed", error))
        })
        .await
    }

    async fn read(&self, path: &TrackPath) -> DomainResult<AudioFile> {
        let file = self.locate(path);
        blocking(move || tags::read(&file)).await
    }

    async fn exists(&self, path: &TrackPath) -> DomainResult<bool> {
        tokio::fs::try_exists(self.locate(path))
            .await
            .map_err(|error| DomainError::internal("media.file.check.failed", error))
    }

    async fn delete(&self, path: &TrackPath) -> DomainResult<()> {
        let (root, file) = (self.root.clone(), self.locate(path));
        blocking(move || {
            delete(&root, &file)
                .map_err(|error| DomainError::internal("media.file.delete.failed", error))
        })
        .await
    }

    async fn stage(&self) -> DomainResult<Box<dyn StagedUpload>> {
        let name = format!("{}.part", Uuid::now_v7());
        let path = self.root.join(STAGING_FOLDER).join(name);
        let upload = FolderUpload::create(self.root.clone(), path)
            .await
            .map_err(|error| DomainError::internal("media.upload.create.failed", error))?;
        Ok(Box::new(upload))
    }
}

/// Walks the folder. One unreadable entry fails the walk: skipping it would mark every track
/// below it as missing.
fn list(root: &Path) -> io::Result<Vec<StoredFile>> {
    let mut files = Vec::new();
    let mut folders = vec![(root.to_path_buf(), String::new())];
    while let Some((folder, prefix)) = folders.pop() {
        for entry in fs::read_dir(&folder)? {
            let entry = entry?;
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                tracing::warn!(path = %entry.path().display(), "media.folder.name.not-utf8");
                continue;
            };
            if name.starts_with('.') {
                continue;
            }
            let path = format!("{prefix}{name}");
            let kind = entry.file_type()?;
            if kind.is_dir() {
                folders.push((entry.path(), format!("{path}/")));
            } else if kind.is_file()
                && let Some((_, extension)) = name.rsplit_once('.')
                && AudioFormat::parse_extension(extension).is_some()
            {
                let Ok(path) = TrackPath::new(path) else {
                    tracing::warn!(path = %entry.path().display(), "media.folder.name.invalid");
                    continue;
                };
                let metadata = match entry.metadata() {
                    Ok(metadata) => metadata,
                    Err(error) if error.kind() == ErrorKind::NotFound => continue,
                    Err(error) => return Err(error),
                };
                files.push(StoredFile {
                    path,
                    size: metadata.len(),
                    modified_at: tags::modified_at(&metadata)?,
                });
            }
        }
    }
    files.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(files)
}

/// Deletes the file, and the folders it leaves empty.
fn delete(root: &Path, file: &Path) -> io::Result<()> {
    match fs::remove_file(file) {
        Ok(()) => {}
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    let folders = file
        .ancestors()
        .skip(1)
        .take_while(|folder| *folder != root);
    for folder in folders {
        // Fails on the first folder that still holds something.
        if fs::remove_dir(folder).is_err() {
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::wav;

    /// One second of silence as WAV, with a title when given.
    fn path(text: &str) -> TrackPath {
        TrackPath::new(text).expect("valid path")
    }

    fn folder() -> (tempfile::TempDir, MusicFolder) {
        let place = tempfile::tempdir().expect("temporary folder");
        let music = MusicFolder::open(place.path()).expect("opened");
        (place, music)
    }

    async fn staged(music: &MusicFolder, bytes: &[u8]) -> Box<dyn StagedUpload> {
        let mut upload = music.stage().await.expect("staged");
        for chunk in bytes.chunks(1000) {
            upload.write(chunk).await.expect("written");
        }
        upload
    }

    fn staged_count(place: &Path) -> usize {
        fs::read_dir(place.join(STAGING_FOLDER))
            .expect("staging folder")
            .count()
    }

    #[tokio::test]
    async fn lists_music_and_skips_everything_else() {
        let (place, music) = folder();
        fs::create_dir_all(place.path().join("a/b")).expect("folders");
        for name in ["a/b/song.WAV", "cover.jpg", ".hidden.wav", "top.wav"] {
            fs::write(place.path().join(name), wav(None)).expect("file");
        }
        #[cfg(unix)]
        std::os::unix::fs::symlink("/etc", place.path().join("link")).expect("link");
        let files = music.list().await.expect("listed");
        let paths: Vec<_> = files.iter().map(|file| file.path.as_str()).collect();
        assert_eq!(paths, ["a/b/song.WAV", "top.wav"]);
        let read = music.read(&path("top.wav")).await.expect("read");
        assert_eq!(
            (read.size, read.modified_at),
            (files[1].size, files[1].modified_at)
        );
    }

    #[tokio::test]
    async fn reads_tags_and_properties() {
        let (place, music) = folder();
        fs::write(place.path().join("song.wav"), wav(Some("Silence"))).expect("file");
        let file = music.read(&path("song.wav")).await.expect("read");
        assert_eq!(file.tags.title.as_deref(), Some("Silence"));
        assert_eq!(file.properties.format, AudioFormat::Wav);
        assert_eq!(file.properties.duration_ms, 1000);
        assert_eq!(file.fingerprint.len(), 32);
    }

    #[tokio::test]
    async fn refuses_files_that_are_no_music() {
        let (place, music) = folder();
        fs::write(place.path().join("fake.mp3"), "not music at all").expect("file");
        let error = music.read(&path("fake.mp3")).await.expect_err("no music");
        assert_eq!(error.code(), "VALIDATION_ERROR");
        let error = music.read(&path("gone.mp3")).await.expect_err("no file");
        assert_eq!(error.code(), "INTERNAL_ERROR");
    }

    #[tokio::test]
    async fn places_an_upload_without_replacing_files() {
        let (place, music) = folder();
        let bytes = wav(Some("One"));
        let mut first = staged(&music, &bytes).await;
        assert_eq!(
            first.read().await.expect("read").tags.title.as_deref(),
            Some("One")
        );
        assert!(first.place(&path("a/one.wav")).await.expect("placed"));
        assert_eq!(
            fs::read(place.path().join("a/one.wav")).expect("file"),
            bytes
        );

        let mut second = staged(&music, &wav(Some("Two"))).await;
        assert!(!second.matches(&path("a/one.wav")).await.expect("compared"));
        assert!(!second.place(&path("a/one.wav")).await.expect("taken"));
        assert_eq!(
            fs::read(place.path().join("a/one.wav")).expect("file"),
            bytes
        );
        let mut same = staged(&music, &bytes).await;
        assert!(same.matches(&path("a/one.wav")).await.expect("compared"));

        assert_eq!(staged_count(place.path()), 2);
        drop((second, same));
        assert_eq!(
            staged_count(place.path()),
            0,
            "dropped uploads leave nothing"
        );
    }

    #[tokio::test]
    async fn opening_clears_abandoned_uploads() {
        let (place, _) = folder();
        fs::write(place.path().join(STAGING_FOLDER).join("old.part"), "x").expect("file");
        MusicFolder::open(place.path()).expect("opened again");
        assert_eq!(staged_count(place.path()), 0);
    }

    #[tokio::test]
    async fn deleting_removes_empty_folders_only() {
        let (place, music) = folder();
        fs::create_dir_all(place.path().join("a/b")).expect("folders");
        fs::write(place.path().join("a/b/one.wav"), "x").expect("file");
        fs::write(place.path().join("a/keep.txt"), "x").expect("file");
        music.delete(&path("a/b/one.wav")).await.expect("deleted");
        assert!(!place.path().join("a/b").exists());
        assert!(place.path().join("a/keep.txt").exists());
        assert!(!music.exists(&path("a/b/one.wav")).await.expect("checked"));
    }
}
