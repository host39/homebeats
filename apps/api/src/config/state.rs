use std::sync::Arc;

use homebeats_core::{
    EditService, LibraryService, LookupService, LyricsService, PlaylistService, ScanService,
    UploadService,
};
use homebeats_database::DbPool;
use homebeats_media::MusicFolder;
use homebeats_security::MediaTickets;
use tokio::sync::Semaphore;

use crate::config::AppConfig;

/// Shared state handed to every handler via `State<AppState>`.
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub db: DbPool,
    pub edits: Arc<EditService>,
    pub library: Arc<LibraryService>,
    pub lookups: Arc<LookupService>,
    pub lyrics: Arc<LyricsService>,
    pub playlists: Arc<PlaylistService>,
    pub scans: Arc<ScanService>,
    pub uploads: Arc<UploadService>,
    /// Bounds how many uploads are received at once.
    pub upload_slots: Arc<Semaphore>,
    pub music: MusicFolder,
    pub tickets: MediaTickets,
}
