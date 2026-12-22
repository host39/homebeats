//! Files the person saves for other programs, in the system's folder for downloads. A web view
//! has no downloads of its own.

use std::io;
use std::path::{Path, PathBuf};

use axum::body::Body;
use futures_util::StreamExt;
use homebeats_core::{DomainError, DomainResult};
use homebeats_offline::ServerClient;
use tokio::fs::{self, File, OpenOptions};
use tokio::io::AsyncWriteExt;

use crate::device::Device;

const MAX_NUMBERED_NAMES: u32 = 1000;

fn failed(error: io::Error) -> DomainError {
    tracing::warn!(error = %error, "device.file.save.failed");
    DomainError::business_rule("The file could not be saved.", "SAVE_FAILED")
}

/// The name without what would lead out of the folder or what a system does not allow.
fn clean(name: &str) -> String {
    let allowed = |letter: char| !letter.is_control() && !r#"\/:*?"<>|"#.contains(letter);
    let name: String = name.chars().filter(|letter| allowed(*letter)).collect();
    let name = name.trim_matches(['.', ' ']);
    if name.is_empty() { "music" } else { name }.to_owned()
}

/// Creates a new file under the name, or under a numbered one when it is taken.
async fn create(folder: &Path, name: &str) -> io::Result<(File, PathBuf)> {
    fs::create_dir_all(folder).await?;
    let name = clean(name);
    let (stem, extension) = match name.rsplit_once('.') {
        Some((stem, extension)) => (stem, format!(".{extension}")),
        None => (name.as_str(), String::new()),
    };
    for number in 1..MAX_NUMBERED_NAMES {
        let mark = if number == 1 {
            String::new()
        } else {
            format!(" ({number})")
        };
        let path = folder.join(format!("{stem}{mark}{extension}"));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .await
        {
            Ok(file) => return Ok((file, path)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    Err(io::ErrorKind::AlreadyExists.into())
}

/// Saves what the page sends.
pub async fn save(folder: &Path, name: &str, body: Body) -> DomainResult<PathBuf> {
    write(folder, name, body).await.map_err(failed)
}

async fn write(folder: &Path, name: &str, body: Body) -> io::Result<PathBuf> {
    let (mut file, path) = create(folder, name).await?;
    let mut chunks = body.into_data_stream();
    while let Some(chunk) = chunks.next().await {
        let written = match chunk.map_err(io::Error::other) {
            Ok(chunk) => file.write_all(&chunk).await,
            Err(error) => Err(error),
        };
        if let Err(error) = written {
            let _ = fs::remove_file(&path).await;
            return Err(error);
        }
    }
    file.flush().await?;
    Ok(path)
}

/// Saves the original file of a track, from this device when it is here.
pub async fn save_track(device: &Device, folder: &Path, id: &str) -> DomainResult<PathBuf> {
    let library = device.library();
    let known = library.as_ref().and_then(|library| library.track(id));
    let track = known.ok_or_else(|| DomainError::not_found("Track", id))?;
    let name = track.path.rsplit('/').next().unwrap_or(&track.path);
    let body = match library.and_then(|library| library.file(id)) {
        Some(copy) => {
            let mut from = File::open(copy).await.map_err(failed)?;
            let (mut file, path) = create(folder, name).await.map_err(failed)?;
            tokio::io::copy(&mut from, &mut file)
                .await
                .map_err(failed)?;
            file.flush().await.map_err(failed)?;
            return Ok(path);
        }
        None => {
            let unreachable =
                || DomainError::business_rule("The server is out of reach.", "OFFLINE");
            let server = device.server().ok_or_else(unreachable)?;
            let token = device.token().ok_or_else(unreachable)?;
            let client = ServerClient::new(device.http.clone(), &server, token);
            let response = client
                .download(id)
                .await
                .map_err(|error| DomainError::business_rule(error.to_string(), "SAVE_FAILED"))?;
            Body::from_stream(response.bytes_stream())
        }
    };
    save(folder, name, body).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_stay_in_the_folder() {
        assert_eq!(clean("../../.bashrc"), "bashrc");
        assert_eq!(clean("AC/DC: Live?.mp3"), "ACDC Live.mp3");
        assert_eq!(clean(" .. "), "music");
    }

    #[tokio::test]
    async fn a_taken_name_gets_a_number() {
        let folder = tempfile::tempdir().expect("a folder");
        for name in ["Mix.m3u", "Mix (2).m3u"] {
            let saved = save(folder.path(), "Mix.m3u", Body::from("#EXTM3U")).await;
            assert_eq!(saved.expect("saved"), folder.path().join(name));
        }
    }
}
