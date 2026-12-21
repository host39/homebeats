use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex as StateMutex, MutexGuard};
use std::time::{Duration, Instant};
use std::{fs, io};

use futures_util::{StreamExt, stream};
use homebeats_contracts::TrackResponse;
use homebeats_core::TrackPath;
use serde::Serialize;
use tokio::io::AsyncWriteExt;
use tokio::sync::{Mutex, watch};

use crate::client::ServerClient;
use crate::copies;
use crate::error::{OfflineError, OfflineResult};
use crate::index::{Copy, Index, StoredPlaylist};
use crate::settings::OfflineSettings;

const PARALLEL_DOWNLOADS: usize = 3;
/// The index is large, so it is not written after every file. A copy it misses is recognized.
const SAVE_INTERVAL: Duration = Duration::from_secs(10);
const MAX_NUMBERED_NAMES: u32 = 1000;

/// How far the device's copies are.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OfflineStatus {
    pub syncing: bool,
    /// Tracks this device should have.
    pub wanted: u64,
    pub ready: u64,
    /// Tracks the server could not deliver in the last sync. The next one tries again.
    pub failed: u64,
    /// Why the last sync stopped.
    pub problem: Option<String>,
}

/// The library as this device has it, readable without a connection.
pub struct OfflineLibrary {
    /// Where the index is kept, away from the music.
    state: PathBuf,
    index: StateMutex<Index>,
    status: watch::Sender<OfflineStatus>,
    /// One sync at a time.
    running: Mutex<()>,
}

/// A track to download, and its place.
struct Download {
    track: TrackResponse,
    standard: TrackPath,
    path: TrackPath,
}

impl OfflineLibrary {
    /// `account` names the server and the person, so that another account starts over.
    pub fn open(state: PathBuf, account: &str) -> OfflineResult<Self> {
        let index = Index::load(&state, account)?;
        Ok(Self {
            state,
            index: StateMutex::new(index),
            status: watch::Sender::default(),
            running: Mutex::default(),
        })
    }

    fn index(&self) -> MutexGuard<'_, Index> {
        self.index.lock().unwrap_or_else(|held| held.into_inner())
    }

    pub fn status(&self) -> watch::Receiver<OfflineStatus> {
        self.status.subscribe()
    }

    pub fn tracks(&self) -> Vec<TrackResponse> {
        self.index().tracks.values().cloned().collect()
    }

    pub fn playlists(&self) -> Vec<StoredPlaylist> {
        self.index().playlists.clone()
    }

    /// Ids of the tracks that play without a connection.
    pub fn ready(&self) -> HashSet<String> {
        self.index().copies.keys().cloned().collect()
    }

    /// The track's file on this device.
    pub fn file(&self, track: &str) -> Option<PathBuf> {
        let index = self.index();
        let copy = index.copies.get(track)?;
        let file = copies::locate(&index.folder, &copy.path);
        file.is_file().then_some(file)
    }

    /// Brings the index and the copies up to date. It can be dropped at any time: the next sync
    /// goes on where this one stopped.
    pub async fn sync(
        &self,
        server: &ServerClient,
        settings: &OfflineSettings,
    ) -> OfflineResult<()> {
        let _running = self.running.lock().await;
        self.status.send_modify(|status| {
            status.syncing = true;
            status.failed = 0;
            status.problem = None;
        });
        let result = self.run(server, settings).await;
        let saved = self.index().save(&self.state);
        let result = result.and(saved.map_err(OfflineError::from));
        self.status.send_modify(|status| {
            status.syncing = false;
            status.problem = result.as_ref().err().map(ToString::to_string);
        });
        result
    }

    async fn run(&self, server: &ServerClient, settings: &OfflineSettings) -> OfflineResult<()> {
        self.follow(server).await?;
        self.load_playlists(server).await?;
        self.index().save(&self.state)?;
        self.prepare_folder(&settings.folder).await?;
        let downloads = self.plan(settings).await?;
        self.download(server, &settings.folder, downloads).await?;
        self.load_lyrics(server, &settings.folder).await
    }

    async fn follow(&self, server: &ServerClient) -> OfflineResult<()> {
        loop {
            let since = self.index().cursor.clone();
            let changes = server.changes(since.as_deref()).await?;
            let more = changes.more;
            self.index().apply(changes);
            if !more {
                return Ok(());
            }
        }
    }

    async fn load_playlists(&self, server: &ServerClient) -> OfflineResult<()> {
        let known = self.playlists();
        let mut playlists = Vec::new();
        for playlist in server.playlists().await? {
            let same = known
                .iter()
                .find(|known| known.id == playlist.id && known.revision == playlist.revision);
            playlists.push(match same {
                Some(same) => same.clone(),
                None => {
                    let entries = server.entries(&playlist.id).await?;
                    StoredPlaylist {
                        id: playlist.id,
                        name: playlist.name,
                        revision: playlist.revision,
                        track_ids: entries.into_iter().map(|entry| entry.track.id).collect(),
                    }
                }
            });
        }
        self.index().playlists = playlists;
        Ok(())
    }

    /// Creates the folder the first time, and moves the copies when it is a new one.
    async fn prepare_folder(&self, folder: &Path) -> OfflineResult<()> {
        let (old, copies) = {
            let index = self.index();
            (index.folder.clone(), index.copies.clone())
        };
        let new = folder.to_owned();
        let copies = blocking(move || prepare(&old, &new, copies)).await?;
        let mut index = self.index();
        index.folder = folder.to_owned();
        index.copies = copies;
        Ok(index.save(&self.state)?)
    }

    /// Deletes copies that are not wanted or out of date, and lists what to download.
    async fn plan(&self, settings: &OfflineSettings) -> OfflineResult<Vec<Download>> {
        let (index, settings) = (self.index().clone(), settings.clone());
        let plan = blocking(move || plan(index, &settings)).await?;
        let ready = plan.copies.len() as u64;
        self.status.send_modify(|status| {
            status.wanted = ready + plan.downloads.len() as u64;
            status.ready = ready;
        });
        self.index().copies = plan.copies;
        Ok(plan.downloads)
    }

    async fn download(
        &self,
        server: &ServerClient,
        folder: &Path,
        downloads: Vec<Download>,
    ) -> OfflineResult<()> {
        let mut results = stream::iter(downloads)
            .map(|download| async move {
                let result = fetch(server, folder, &download).await;
                (download.track.id, result)
            })
            .buffer_unordered(PARALLEL_DOWNLOADS);
        let mut saved = Instant::now();
        while let Some((id, result)) = results.next().await {
            match result {
                Ok(Some(copy)) => {
                    self.index().copies.insert(id, copy);
                    self.status.send_modify(|status| status.ready += 1);
                }
                // This track only. The connection and the disk are fine.
                Ok(None) | Err(OfflineError::Refused(_)) => {
                    self.status.send_modify(|status| status.failed += 1);
                }
                Err(error) => return Err(error),
            }
            if saved.elapsed() > SAVE_INTERVAL {
                self.index().save(&self.state)?;
                saved = Instant::now();
            }
        }
        Ok(())
    }

    async fn load_lyrics(&self, server: &ServerClient, folder: &Path) -> OfflineResult<()> {
        let stale: Vec<String> = {
            let index = self.index();
            let stale = index.copies.iter().filter(|(_, copy)| copy.lyrics_stale);
            stale.map(|(id, _)| id.clone()).collect()
        };
        let mut results = stream::iter(stale)
            .map(|id| async move {
                let lyrics = server.lyrics(&id).await;
                (id, lyrics)
            })
            .buffer_unordered(PARALLEL_DOWNLOADS);
        while let Some((id, lyrics)) = results.next().await {
            let lyrics = match lyrics {
                Ok(lyrics) => lyrics,
                Err(OfflineError::Refused(_)) => continue,
                Err(error) => return Err(error),
            };
            if let Some(copy) = self.index().copies.get_mut(&id) {
                let text = lyrics.map(|lyrics| lyrics.text);
                copies::save_lyrics(folder, copy, text.as_deref())?;
            }
        }
        Ok(())
    }
}

/// Runs work on many files away from the threads that answer the app.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> OfflineResult<T> + Send + 'static,
) -> OfflineResult<T> {
    let done = tokio::task::spawn_blocking(work).await;
    done.map_err(io::Error::from)?
}

fn prepare(
    old: &Path,
    new: &Path,
    mut copies: BTreeMap<String, Copy>,
) -> OfflineResult<BTreeMap<String, Copy>> {
    if old != new {
        fs::create_dir_all(new)?;
        for copy in copies.values_mut() {
            copies::relocate(old, new, copy)?;
        }
    } else if !new.is_dir() {
        // An unplugged drive looks like this. Its copies must not be downloaded again to
        // whatever is at that place now.
        if !copies.is_empty() {
            return Err(OfflineError::FolderMissing);
        }
        fs::create_dir_all(new)?;
    }
    Ok(copies)
}

struct Plan {
    copies: BTreeMap<String, Copy>,
    downloads: Vec<Download>,
}

fn plan(index: Index, settings: &OfflineSettings) -> OfflineResult<Plan> {
    let folder = &settings.folder;
    let mut wanted = BTreeMap::new();
    for (id, track) in index.tracks {
        if settings.downloads.include(&track, &index.playlists)
            && let Some(standard) = copies::standard_path(&track)
        {
            wanted.insert(id, (track, standard));
        }
    }

    let mut copies = BTreeMap::new();
    // Lowercase, because some file systems do not tell upper from lower case.
    let mut used = HashSet::new();
    for (id, copy) in index.copies {
        let current = wanted.get(&id).is_some_and(|(track, standard)| {
            track.size == copy.size
                && track.modified_at == copy.modified_at
                && standard.as_str() == copy.standard_path
        });
        if current && copies::untouched(folder, &copy)? {
            used.insert(copy.path.to_lowercase());
            wanted.remove(&id);
            copies.insert(id, copy);
        } else {
            copies::delete(folder, &copy)?;
        }
    }

    let mut downloads = Vec::new();
    for (id, (track, standard)) in wanted {
        let numbered = (2..=MAX_NUMBERED_NAMES).map(|number| standard.numbered(number));
        for path in std::iter::once(standard.clone()).chain(numbered) {
            if used.contains(&path.as_str().to_lowercase()) {
                continue;
            }
            if let Some(copy) = copies::recognize(folder, &track, &standard, &path)? {
                copies.insert(id, copy);
            } else if copies::taken(folder, &path) {
                continue;
            } else {
                downloads.push(Download {
                    track,
                    standard,
                    path: path.clone(),
                });
            }
            used.insert(path.as_str().to_lowercase());
            break;
        }
    }
    Ok(Plan { copies, downloads })
}

/// `None` when the server's file is not the one it announced, as after an edit in between.
async fn fetch(
    server: &ServerClient,
    folder: &Path,
    download: &Download,
) -> OfflineResult<Option<Copy>> {
    let track = &download.track;
    let response = server.download(&track.id).await?;
    let draft = copies::work_file(folder, &track.id)?;
    let written = write(response, &draft, track.size).await;
    if !matches!(written, Ok(true)) {
        let _ = fs::remove_file(&draft);
        return written.map(|_| None);
    }
    let copy = copies::place(folder, &draft, track, &download.standard, &download.path)?;
    Ok(Some(copy))
}

async fn write(response: reqwest::Response, draft: &Path, size: u64) -> OfflineResult<bool> {
    let mut file = tokio::fs::File::create(draft).await?;
    let mut written = 0;
    let mut chunks = response.bytes_stream();
    while let Some(chunk) = chunks.next().await {
        let chunk = chunk.map_err(OfflineError::Unreachable)?;
        written += chunk.len() as u64;
        if written > size {
            return Ok(false);
        }
        file.write_all(&chunk).await?;
    }
    file.flush().await?;
    file.sync_all().await?;
    Ok(written == size)
}
