use std::fs::{self, File, OpenOptions};
use std::io::{self, BufReader, ErrorKind, Read};
use std::path::{Path, PathBuf};

use async_trait::async_trait;
use homebeats_core::{AudioFile, DomainError, DomainResult, StagedUpload, TrackPath};
use tokio::io::AsyncWriteExt;

use crate::{blocking, tags};

/// An upload in the staging folder. Its file goes away with it unless it was placed.
pub struct FolderUpload {
    root: PathBuf,
    path: PathBuf,
    /// Open while bytes arrive.
    file: Option<tokio::fs::File>,
}

impl FolderUpload {
    pub async fn create(root: PathBuf, path: PathBuf) -> io::Result<Self> {
        let file = tokio::fs::File::create_new(&path).await?;
        Ok(Self {
            root,
            path,
            file: Some(file),
        })
    }

    /// Everything on disk, before the file is read or moved.
    async fn close(&mut self) -> DomainResult<()> {
        if let Some(mut file) = self.file.take() {
            file.flush().await.map_err(write_failed)?;
            file.sync_all().await.map_err(write_failed)?;
        }
        Ok(())
    }
}

impl Drop for FolderUpload {
    fn drop(&mut self) {
        match fs::remove_file(&self.path) {
            Ok(()) => {}
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => tracing::warn!(error = %error, "media.upload.cleanup.failed"),
        }
    }
}

pub fn write_failed(error: io::Error) -> DomainError {
    if matches!(
        error.kind(),
        ErrorKind::StorageFull | ErrorKind::QuotaExceeded
    ) {
        return DomainError::business_rule("The server's music disk is full.", "STORAGE_FULL");
    }
    DomainError::internal("media.upload.write.failed", error)
}

#[async_trait]
impl StagedUpload for FolderUpload {
    async fn write(&mut self, chunk: &[u8]) -> DomainResult<()> {
        match &mut self.file {
            Some(file) => file.write_all(chunk).await.map_err(write_failed),
            None => Err(DomainError::validation("The upload is already complete.")),
        }
    }

    async fn read(&mut self) -> DomainResult<AudioFile> {
        self.close().await?;
        let path = self.path.clone();
        blocking(move || tags::read(&path)).await
    }

    async fn matches(&mut self, path: &TrackPath) -> DomainResult<bool> {
        self.close().await?;
        let (upload, stored) = (self.path.clone(), self.root.join(path.as_str()));
        blocking(move || {
            same_bytes(&upload, &stored)
                .map_err(|error| DomainError::internal("media.upload.compare.failed", error))
        })
        .await
    }

    async fn place(&mut self, path: &TrackPath) -> DomainResult<bool> {
        self.close().await?;
        let (upload, target) = (self.path.clone(), self.root.join(path.as_str()));
        blocking(move || move_into(&upload, &target).map_err(write_failed)).await
    }
}

fn move_into(upload: &Path, target: &Path) -> io::Result<bool> {
    if let Some(folder) = target.parent() {
        fs::create_dir_all(folder)?;
    }
    // Creating the file first claims the name; a plain rename would replace an existing file.
    match OpenOptions::new().write(true).create_new(true).open(target) {
        Ok(_) => {}
        Err(error) if error.kind() == ErrorKind::AlreadyExists => return Ok(false),
        Err(error) => return Err(error),
    }
    if let Err(error) = fs::rename(upload, target) {
        fs::remove_file(target)?;
        return Err(error);
    }
    Ok(true)
}

fn same_bytes(left: &Path, right: &Path) -> io::Result<bool> {
    let right = match File::open(right) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error),
    };
    let left = File::open(left)?;
    if left.metadata()?.len() != right.metadata()?.len() {
        return Ok(false);
    }
    let (mut left, mut right) = (BufReader::new(left), BufReader::new(right));
    let (mut left_chunk, mut right_chunk) = (vec![0; 64 * 1024], vec![0; 64 * 1024]);
    loop {
        let count = left.read(&mut left_chunk)?;
        if count == 0 {
            return Ok(true);
        }
        right.read_exact(&mut right_chunk[..count])?;
        if left_chunk[..count] != right_chunk[..count] {
            return Ok(false);
        }
    }
}
