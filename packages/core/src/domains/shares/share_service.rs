use std::sync::Arc;

use jiff::{SignedDuration, Timestamp};
use uuid::Uuid;

use crate::domains::library::{LibraryRepository, Track, TrackQuery};
use crate::domains::playlists::{MAX_PLAYLIST_TRACKS, PlaylistRepository};
use crate::domains::shares::share::{NewShare, Share, ShareLinks, ShareRepository, ShareSubject};
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::types::{PaginationOptions, UserId};

pub const MAX_SHARE_DAYS: u16 = 30;

/// Links to one track, album, or playlist. Whoever has a link can play what it opens, download
/// it when the owner allowed that, and nothing else, until it ends or its owner deletes it.
pub struct ShareService {
    shares: Arc<dyn ShareRepository>,
    links: Arc<dyn ShareLinks>,
    library: Arc<dyn LibraryRepository>,
    playlists: Arc<dyn PlaylistRepository>,
}

impl ShareService {
    pub fn new(
        shares: Arc<dyn ShareRepository>,
        links: Arc<dyn ShareLinks>,
        library: Arc<dyn LibraryRepository>,
        playlists: Arc<dyn PlaylistRepository>,
    ) -> Self {
        Self {
            shares,
            links,
            library,
            playlists,
        }
    }

    pub async fn list(&self, owner: UserId) -> DomainResult<Vec<Share>> {
        self.shares.list(owner, Timestamp::now()).await
    }

    /// People share any track or album, and their own playlists.
    pub async fn create(
        &self,
        owner: UserId,
        subject: ShareSubject,
        days: u16,
        downloadable: bool,
    ) -> DomainResult<Share> {
        if !(1..=MAX_SHARE_DAYS).contains(&days) {
            let message = format!("A link lasts 1 to {MAX_SHARE_DAYS} days.");
            return Err(DomainError::validation(message).with_field("days"));
        }
        let name = match subject {
            ShareSubject::Track(id) => self.library.track(id).await?.map(|track| track.title),
            ShareSubject::Album(id) => self.library.album(id).await?.map(|album| album.title),
            ShareSubject::Playlist(id) => {
                let playlist = self.playlists.get(owner, id).await?;
                playlist.map(|playlist| playlist.name)
            }
        };
        let name = name.ok_or_else(|| missing(subject))?;
        // The precision the answer shows.
        let created_at = Timestamp::from_second(Timestamp::now().as_second()).unwrap_or_default();
        self.shares
            .create(&NewShare {
                owner,
                subject,
                name,
                downloadable,
                created_at,
                expires_at: created_at + SignedDuration::from_hours(24 * i64::from(days)),
            })
            .await
    }

    pub async fn delete(&self, owner: UserId, id: Uuid) -> DomainResult<()> {
        if self.shares.delete(owner, id).await? {
            return Ok(());
        }
        Err(DomainError::not_found("Link", id))
    }

    /// The secret part of a share's link. Its owner can look it up again.
    pub fn token(&self, share: &Share) -> String {
        self.links.token(share.id)
    }

    /// The share behind a link, or `None` for a wrong, ended, or deleted one.
    pub async fn open(&self, token: &str) -> DomainResult<Option<Share>> {
        match self.links.open(token) {
            Some(id) => self.shares.get(id, Timestamp::now()).await,
            None => Ok(None),
        }
    }

    /// What the link opens now. Changes to the playlist or album show.
    pub async fn tracks(&self, share: &Share) -> DomainResult<Vec<Track>> {
        match share.subject {
            ShareSubject::Track(id) => Ok(self.library.track(id).await?.into_iter().collect()),
            ShareSubject::Album(id) => {
                let query = TrackQuery {
                    album_id: Some(id),
                    page: PaginationOptions {
                        limit: u32::try_from(MAX_PLAYLIST_TRACKS).unwrap_or(u32::MAX),
                        offset: 0,
                    },
                    ..TrackQuery::default()
                };
                Ok(self.library.tracks(&query).await?.items)
            }
            ShareSubject::Playlist(id) => {
                let entries = self.playlists.entries(id).await?;
                Ok(entries.into_iter().map(|entry| entry.track).collect())
            }
        }
    }

    /// One of the share's tracks. Any other track of the library reads as missing.
    pub async fn track(&self, share: &Share, id: Uuid) -> DomainResult<Track> {
        let track = self.library.track(id).await?;
        let shared = match (share.subject, &track) {
            (_, None) => false,
            (ShareSubject::Track(shared), Some(_)) => shared == id,
            (ShareSubject::Album(album), Some(track)) => track.album_id == album,
            (ShareSubject::Playlist(playlist), Some(_)) => {
                self.playlists.holds(playlist, id).await?
            }
        };
        track
            .filter(|_| shared)
            .ok_or_else(|| DomainError::not_found("Track", id))
    }
}

fn missing(subject: ShareSubject) -> DomainError {
    match subject {
        ShareSubject::Track(id) => DomainError::not_found("Track", id),
        ShareSubject::Album(id) => DomainError::not_found("Album", id),
        ShareSubject::Playlist(id) => DomainError::not_found("Playlist", id),
    }
}
