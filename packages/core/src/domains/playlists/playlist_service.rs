use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use uuid::Uuid;

use crate::domains::library::{LibraryRepository, TrackPath};
use crate::domains::playlists::m3u::{M3uFile, find_paths};
use crate::domains::playlists::playlist::{
    MAX_PLAYLIST_TRACKS, Playlist, PlaylistEntry, playlist_name,
};
use crate::domains::playlists::playlist_repository::PlaylistRepository;
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::types::UserId;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImportedPlaylist {
    pub playlist: Playlist,
    /// Paths of the file that match no track, or more than one.
    pub unmatched: Vec<String>,
}

/// People see and change only their own playlists. Every edit is one small step (add, remove,
/// move), so edits from two devices both count instead of one overwriting the other.
pub struct PlaylistService {
    playlists: Arc<dyn PlaylistRepository>,
    library: Arc<dyn LibraryRepository>,
}

impl PlaylistService {
    pub fn new(
        playlists: Arc<dyn PlaylistRepository>,
        library: Arc<dyn LibraryRepository>,
    ) -> Self {
        Self { playlists, library }
    }

    pub async fn list(&self, owner: UserId) -> DomainResult<Vec<Playlist>> {
        self.playlists.list(owner).await
    }

    pub async fn get(&self, owner: UserId, id: Uuid) -> DomainResult<Playlist> {
        let playlist = self.playlists.get(owner, id).await?;
        playlist.ok_or_else(|| DomainError::not_found("Playlist", id))
    }

    pub async fn entries(&self, owner: UserId, id: Uuid) -> DomainResult<Vec<PlaylistEntry>> {
        self.get(owner, id).await?;
        self.playlists.entries(id).await
    }

    pub async fn create(
        &self,
        owner: UserId,
        name: &str,
        tracks: &[Uuid],
    ) -> DomainResult<Playlist> {
        let name = playlist_name(name)?;
        self.check_tracks(tracks, 0).await?;
        let id = self.playlists.create(owner, &name, tracks).await?;
        self.get(owner, id).await
    }

    pub async fn rename(&self, owner: UserId, id: Uuid, name: &str) -> DomainResult<Playlist> {
        let name = playlist_name(name)?;
        found(
            self.playlists.rename(owner, id, &name).await?,
            "Playlist",
            id,
        )?;
        self.get(owner, id).await
    }

    pub async fn append(&self, owner: UserId, id: Uuid, tracks: &[Uuid]) -> DomainResult<Playlist> {
        let playlist = self.get(owner, id).await?;
        self.check_tracks(tracks, playlist.track_count).await?;
        found(
            self.playlists.append(owner, id, tracks).await?,
            "Playlist",
            id,
        )?;
        self.get(owner, id).await
    }

    /// Puts these tracks in place of what the playlist holds, for players that send whole lists.
    pub async fn replace(
        &self,
        owner: UserId,
        id: Uuid,
        tracks: &[Uuid],
    ) -> DomainResult<Playlist> {
        self.check_tracks(tracks, 0).await?;
        found(
            self.playlists.replace(owner, id, tracks).await?,
            "Playlist",
            id,
        )?;
        self.get(owner, id).await
    }

    pub async fn remove(&self, owner: UserId, id: Uuid, entry: Uuid) -> DomainResult<()> {
        let removed = self.playlists.remove(owner, id, entry).await?;
        found(removed, "Playlist entry", entry)
    }

    pub async fn move_entry(
        &self,
        owner: UserId,
        id: Uuid,
        entry: Uuid,
        before: Option<Uuid>,
    ) -> DomainResult<Playlist> {
        if before != Some(entry) {
            let moved = self.playlists.move_entry(owner, id, entry, before).await?;
            found(moved, "Playlist entry", entry)?;
        }
        self.get(owner, id).await
    }

    pub async fn delete(&self, owner: UserId, id: Uuid) -> DomainResult<()> {
        found(self.playlists.delete(owner, id).await?, "Playlist", id)
    }

    /// The playlist and its M3U text, for a file in the root of the music folder.
    pub async fn export(&self, owner: UserId, id: Uuid) -> DomainResult<(Playlist, String)> {
        let playlist = self.get(owner, id).await?;
        let entries = self.playlists.entries(id).await?;
        let text = M3uFile::write(&playlist.name, entries.iter().map(|entry| &entry.track));
        Ok((playlist, text))
    }

    /// Creates a playlist from M3U text. `name` wins over the one in the file.
    pub async fn import(
        &self,
        owner: UserId,
        name: Option<&str>,
        text: &str,
    ) -> DomainResult<ImportedPlaylist> {
        let file = M3uFile::parse(text);
        if file.paths.is_empty() {
            return Err(DomainError::validation("This file names no tracks."));
        }
        if file.paths.len() > MAX_PLAYLIST_TRACKS {
            return Err(too_long());
        }
        let name = playlist_name(name.or(file.name.as_deref()).unwrap_or("Imported Playlist"))?;
        let files = self.library.files().await?;
        let (ids, paths): (Vec<Uuid>, Vec<TrackPath>) = files
            .into_iter()
            .filter(|file| !file.missing)
            .map(|file| (file.id, file.path))
            .unzip();
        let by_path: HashMap<&TrackPath, Uuid> = paths.iter().zip(ids).collect();

        let mut tracks = Vec::new();
        let mut unmatched = Vec::new();
        for (written, path) in file.paths.iter().zip(find_paths(&file.paths, &paths)) {
            match path.and_then(|path| by_path.get(path)) {
                Some(id) => tracks.push(*id),
                None => unmatched.push(written.clone()),
            }
        }
        if tracks.is_empty() {
            return Err(DomainError::business_rule(
                "None of the tracks in this file are in the library.",
                "PLAYLIST_UNMATCHED",
            ));
        }
        let id = self.playlists.create(owner, &name, &tracks).await?;
        Ok(ImportedPlaylist {
            playlist: self.get(owner, id).await?,
            unmatched,
        })
    }

    async fn check_tracks(&self, tracks: &[Uuid], existing: u64) -> DomainResult<()> {
        let existing = usize::try_from(existing).unwrap_or(usize::MAX);
        if existing.saturating_add(tracks.len()) > MAX_PLAYLIST_TRACKS {
            return Err(too_long());
        }
        let wanted: HashSet<Uuid> = tracks.iter().copied().collect();
        let known = self.library.known_tracks(tracks).await?;
        match wanted.difference(&known).next() {
            Some(id) => Err(DomainError::not_found("Track", id)),
            None => Ok(()),
        }
    }
}

fn too_long() -> DomainError {
    DomainError::validation(format!(
        "A playlist holds at most {MAX_PLAYLIST_TRACKS} tracks."
    ))
}

fn found(done: bool, name: &str, id: Uuid) -> DomainResult<()> {
    if done {
        return Ok(());
    }
    Err(DomainError::not_found(name, id))
}
