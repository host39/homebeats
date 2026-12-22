use std::sync::Arc;

use homebeats_core::{
    EditService, HistoryService, ImportService, LibraryService, LookupService, LyricsService,
    PlayerService, PlaylistService, ScanService, ShareService, UploadService,
};
use homebeats_database::DbPool;
use homebeats_media::MusicFolder;
use homebeats_security::MediaTickets;
use tokio::sync::Semaphore;

use crate::config::AppConfig;
use crate::helpers::auth::Identity;

/// Shared state handed to every handler via `State<AppState>`.
#[derive(Clone)]
pub struct AppState {
    pub identity: Identity,
    pub config: Arc<AppConfig>,
    pub db: DbPool,
    pub edits: Arc<EditService>,
    pub history: Arc<HistoryService>,
    pub imports: Arc<ImportService>,
    pub library: Arc<LibraryService>,
    pub lookups: Arc<LookupService>,
    pub lyrics: Arc<LyricsService>,
    pub players: Arc<PlayerService>,
    pub playlists: Arc<PlaylistService>,
    pub scans: Arc<ScanService>,
    pub shares: Arc<ShareService>,
    pub uploads: Arc<UploadService>,
    /// Bounds how many uploads are received at once.
    pub upload_slots: Arc<Semaphore>,
    pub music: MusicFolder,
    pub tickets: MediaTickets,
}
