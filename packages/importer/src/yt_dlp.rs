use std::io;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use async_trait::async_trait;
use homebeats_core::{
    DomainError, DomainResult, ImportRequest, SourceDownload, SourceImporter, SourceItem,
    StagedUpload,
};
use serde::Deserialize;
use tempfile::TempDir;
use tokio::fs::File;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader, Lines};
use tokio::process::{Child, ChildStderr, ChildStdout, Command};
use tokio::time::Instant;

/// Tracks of one playlist or album.
const MAX_ITEMS: &str = "200";
const TIME_LIMIT: Duration = Duration::from_secs(2 * 60 * 60);
const MAX_PROBLEM_LETTERS: usize = 300;
const CHUNK_BYTES: usize = 64 * 1024;
/// What the program may see of the server's environment, which holds secrets.
const PASSED_VARIABLES: [&str; 8] = [
    "PATH",
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "NO_PROXY",
    "http_proxy",
    "https_proxy",
    "no_proxy",
    "SSL_CERT_FILE",
];

/// The installed yt-dlp.
pub struct YtDlp {
    program: PathBuf,
    /// Holds a folder for each running import.
    work: PathBuf,
    max_file_bytes: u64,
}

impl YtDlp {
    /// Empties `work`, which only this program uses.
    pub fn new(program: PathBuf, work: PathBuf, max_file_bytes: u64) -> DomainResult<Self> {
        let prepare = || {
            match std::fs::remove_dir_all(&work) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
                _ => {}
            }
            std::fs::create_dir_all(&work)?;
            // The program prints full paths, which are compared with this one.
            work.canonicalize()
        };
        let work =
            prepare().map_err(|error| DomainError::internal("importer.folder.failed", error))?;
        Ok(Self {
            program,
            work,
            max_file_bytes,
        })
    }

    fn command(&self, request: &ImportRequest, folder: &Path) -> Command {
        let mut command = Command::new(&self.program);
        command
            .env_clear()
            .env("HOME", folder)
            .env("PYTHONUTF8", "1")
            .args([
                "--ignore-config",
                "--no-cache-dir",
                "--no-remote-components",
            ])
            // Only websites it knows. The generic mode would fetch any address, also inside the
            // operator's network.
            .args(["--ies", "default,-generic"])
            .args(["--format", "bestaudio/best", "--extract-audio"])
            // Keeps the site's own audio instead of encoding it again.
            .args(["--audio-format", "best"])
            .args([
                "--embed-metadata",
                "--no-embed-chapters",
                "--no-embed-info-json",
            ])
            .args(["--embed-thumbnail", "--convert-thumbnails", "jpg"])
            .args(["--socket-timeout", "30", "--playlist-end", MAX_ITEMS])
            .args(["--max-filesize", &self.max_file_bytes.to_string()])
            .arg(if request.whole_list {
                "--yes-playlist"
            } else {
                "--no-playlist"
            })
            .args(["--output", "%(autonumber)s.%(ext)s"])
            .args(["--print", "after_move:%(.{title,filepath})j"])
            .args(["--no-progress", "--no-warnings"])
            .arg("--")
            .arg(&request.address)
            .current_dir(folder)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        for name in PASSED_VARIABLES {
            if let Some(value) = std::env::var_os(name) {
                command.env(name, value);
            }
        }
        command
    }
}

#[async_trait]
impl SourceImporter for YtDlp {
    async fn start(&self, request: &ImportRequest) -> DomainResult<Box<dyn SourceDownload>> {
        let failed = |error| DomainError::internal("importer.start.failed", error);
        let folder = TempDir::new_in(&self.work).map_err(failed)?;
        let mut program = self
            .command(request, folder.path())
            .spawn()
            .map_err(failed)?;
        let (Some(files), Some(problems)) = (program.stdout.take(), program.stderr.take()) else {
            return Err(failed(io::Error::other("no output")));
        };
        Ok(Box::new(Download {
            files: Some(BufReader::new(files).lines()),
            problems: Some(BufReader::new(problems).lines()),
            deadline: Instant::now() + TIME_LIMIT,
            max_file_bytes: self.max_file_bytes,
            current: None,
            empty: true,
            _program: program,
            folder,
        }))
    }
}

/// The line yt-dlp prints for a finished file.
#[derive(Deserialize)]
struct FinishedFile {
    title: Option<String>,
    filepath: PathBuf,
}

struct Download {
    files: Option<Lines<BufReader<ChildStdout>>>,
    problems: Option<Lines<BufReader<ChildStderr>>>,
    deadline: Instant,
    max_file_bytes: u64,
    current: Option<PathBuf>,
    empty: bool,
    /// Killed when dropped, before its folder is deleted.
    _program: Child,
    folder: TempDir,
}

enum Line {
    File(Option<String>),
    Problem(Option<String>),
}

fn unreadable(error: io::Error) -> DomainError {
    DomainError::internal("importer.output.failed", error)
}

impl Download {
    async fn line(&mut self) -> DomainResult<Option<Line>> {
        let read = match (&mut self.files, &mut self.problems) {
            (Some(files), Some(problems)) => tokio::select! {
                line = files.next_line() => Line::File(line.map_err(unreadable)?),
                line = problems.next_line() => Line::Problem(line.map_err(unreadable)?),
            },
            (Some(files), None) => Line::File(files.next_line().await.map_err(unreadable)?),
            (None, Some(problems)) => {
                Line::Problem(problems.next_line().await.map_err(unreadable)?)
            }
            (None, None) => return Ok(None),
        };
        Ok(Some(read))
    }

    async fn discard_current(&mut self) {
        if let Some(file) = self.current.take() {
            // The whole folder goes at the end. This only frees the space early.
            let _ = tokio::fs::remove_file(file).await;
        }
    }

    fn finished(&mut self, line: &str) -> Option<SourceItem> {
        let file: FinishedFile = serde_json::from_str(line).ok()?;
        if !file.filepath.starts_with(self.folder.path()) {
            tracing::warn!("importer.file.outside-folder");
            return None;
        }
        self.current = Some(file.filepath);
        Some(SourceItem::File {
            title: file.title.unwrap_or_else(|| "Untitled".to_owned()),
        })
    }
}

#[async_trait]
impl SourceDownload for Download {
    async fn next(&mut self) -> DomainResult<Option<SourceItem>> {
        self.discard_current().await;
        loop {
            let line = tokio::time::timeout_at(self.deadline, self.line()).await;
            let line = line.map_err(|_| {
                DomainError::business_rule("The import took too long.", "IMPORT_TIMEOUT")
            })??;
            let item = match line {
                Some(Line::File(Some(line))) => self.finished(&line),
                Some(Line::Problem(Some(line))) => problem(&line).map(SourceItem::Problem),
                Some(Line::File(None)) => {
                    self.files = None;
                    None
                }
                Some(Line::Problem(None)) => {
                    self.problems = None;
                    None
                }
                None if self.empty => {
                    return Err(DomainError::business_rule(
                        "Nothing to import was found at this address.",
                        "IMPORT_EMPTY",
                    ));
                }
                None => return Ok(None),
            };
            if item.is_some() {
                self.empty = false;
                return Ok(item);
            }
        }
    }

    async fn copy_to(&mut self, upload: &mut dyn StagedUpload) -> DomainResult<()> {
        let failed = |error| DomainError::internal("importer.file.failed", error);
        let Some(path) = &self.current else {
            return Err(failed(io::Error::other("no current file")));
        };
        let mut file = File::open(path).await.map_err(failed)?;
        // `--max-filesize` does not cover every kind of download.
        if file.metadata().await.map_err(failed)?.len() > self.max_file_bytes {
            return Err(DomainError::validation(
                "This file is larger than the server accepts.",
            ));
        }
        let mut chunk = vec![0; CHUNK_BYTES];
        loop {
            let read = file.read(&mut chunk).await.map_err(failed)?;
            if read == 0 {
                return Ok(());
            }
            upload.write(&chunk[..read]).await?;
        }
    }
}

/// What an error line says to a person: `ERROR: [site] id: Reason. Advice for developers`.
fn problem(line: &str) -> Option<String> {
    let text = line.strip_prefix("ERROR: ")?;
    if text.starts_with("Unsupported URL") || text.contains("No suitable extractor") {
        return Some("Homebeats cannot import from this website.".to_owned());
    }
    let text = match text
        .strip_prefix('[')
        .and_then(|text| text.split_once("] "))
    {
        Some((_, text)) => text.split_once(": ").map_or(text, |(_, reason)| reason),
        None => text,
    };
    let end = ["; please report", " (caused by", ". Use --", ". See  http"]
        .iter()
        .filter_map(|advice| text.find(advice))
        .min();
    let text = end.map_or(text, |end| &text[..end]);
    let mut reason: String = text.chars().take(MAX_PROBLEM_LETTERS).collect();
    if !reason.ends_with('.') {
        reason.push('.');
    }
    Some(reason)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    use homebeats_core::{AudioFile, TrackPath};

    use super::*;

    /// Runs `script` in place of yt-dlp.
    fn importer(folder: &TempDir, script: &str) -> YtDlp {
        let program = folder.path().join("yt-dlp");
        fs::write(&program, format!("#!/bin/sh\n{script}\n")).expect("written");
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("executable");
        YtDlp::new(program, folder.path().join("work"), 10).expect("prepared")
    }

    async fn start(importer: &YtDlp) -> Box<dyn SourceDownload> {
        let request = ImportRequest::new("https://example.com/song", false).expect("valid");
        importer.start(&request).await.expect("started")
    }

    #[derive(Default)]
    struct Received(Vec<u8>);

    #[async_trait]
    impl StagedUpload for Received {
        async fn write(&mut self, chunk: &[u8]) -> DomainResult<()> {
            self.0.extend_from_slice(chunk);
            Ok(())
        }

        async fn read(&mut self) -> DomainResult<AudioFile> {
            Err(DomainError::validation("Not music."))
        }

        async fn matches(&mut self, _path: &TrackPath) -> DomainResult<bool> {
            Ok(false)
        }

        async fn place(&mut self, _path: &TrackPath) -> DomainResult<bool> {
            Ok(false)
        }
    }

    #[tokio::test]
    async fn hands_over_files_and_problems() {
        let folder = tempfile::tempdir().expect("a folder");
        let script = r#"
            [ -z "$CARGO_PKG_NAME" ] || exit 1
            printf audio > 1.opus
            echo "{\"title\": \"Song\", \"filepath\": \"$PWD/1.opus\"}"
            echo '{"title": "Outside", "filepath": "/etc/passwd"}'
            printf 'much more audio' > 2.opus
            sleep 0.1
            echo 'ERROR: [site] abc: Private video. Use --cookies for this' >&2
            sleep 0.1
            echo "{\"title\": \"Long\", \"filepath\": \"$PWD/2.opus\"}""#;
        let importer = importer(&folder, script);
        let mut download = start(&importer).await;

        let file = |title: &str| SourceItem::File {
            title: title.to_owned(),
        };
        assert_eq!(download.next().await.expect("read"), Some(file("Song")));
        let mut received = Received::default();
        download.copy_to(&mut received).await.expect("copied");
        assert_eq!(received.0, b"audio");
        let problem = SourceItem::Problem("Private video.".to_owned());
        assert_eq!(download.next().await.expect("read"), Some(problem));
        assert_eq!(download.next().await.expect("read"), Some(file("Long")));
        let error = download.copy_to(&mut received).await.expect_err("too long");
        assert_eq!(error.code(), "VALIDATION_ERROR");
        assert_eq!(download.next().await.expect("read"), None);
        drop(download);
        let left = fs::read_dir(folder.path().join("work")).expect("listed");
        assert_eq!(left.count(), 0, "the download cleans up");
    }

    #[tokio::test]
    async fn says_when_there_is_nothing() {
        let folder = tempfile::tempdir().expect("a folder");
        let importer = importer(&folder, "exit 0");
        let error = start(&importer).await.next().await.expect_err("empty");
        assert_eq!(error.code(), "IMPORT_EMPTY");
    }

    #[test]
    fn shortens_errors_for_people() {
        for (line, expected) in [
            (
                "ERROR: No suitable extractor found for URL http://10.0.0.1/",
                "Homebeats cannot import from this website.",
            ),
            (
                "ERROR: [site] id: HTTP Error 404: Not Found (caused by <HTTPError>); please report",
                "HTTP Error 404: Not Found.",
            ),
            ("ERROR: Disk full", "Disk full."),
        ] {
            assert_eq!(problem(line).as_deref(), Some(expected));
        }
        assert_eq!(problem("Deprecated feature"), None);
    }
}
