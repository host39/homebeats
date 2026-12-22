//! HTTP adapter: builds the axum app from its dependencies.
//!
//! The server gets its dependencies from [`helpers::bootstrap::ApiContext::create`].
//! Route handlers never wire services themselves.

pub mod config;
pub mod helpers;
pub mod routes;

use std::sync::Arc;

use axum::Router;
use axum::extract::Request;
use axum::middleware::from_fn;
use homebeats_core::{
    EditService, HistoryService, ImportService, LibraryRepository, LibraryService, LookupService,
    LyricsService, MusicCatalog, MusicStore, PlayerService, PlaylistRepository, PlaylistService,
    ScanService, ShareService, SourceImporter, UploadService,
};
use homebeats_database::DbPool;
use homebeats_database::repositories::{
    SqlxHistoryRepository, SqlxLibraryRepository, SqlxPlayerPasswordRepository,
    SqlxPlaylistRepository, SqlxShareRepository,
};
use homebeats_media::MusicFolder;
use homebeats_middleware::{
    CorsOptions, catch_panics, cors, method_not_allowed, not_found, request_id, request_logger,
    security_headers,
};
use homebeats_security::{MediaTickets, PlayerPasswords, ShareTokens};
use tokio::sync::{Mutex, Semaphore};

pub use crate::config::{AppConfig, AppState};
use crate::helpers::auth::Identity;

/// Uploads received at once. Each keeps a file and a connection open.
const MAX_UPLOADS: usize = 8;

pub struct AppDependencies {
    pub config: AppConfig,
    pub db: DbPool,
    pub identity: Identity,
    pub music: MusicFolder,
    /// `None` turns lookups off.
    pub catalog: Option<Arc<dyn MusicCatalog>>,
    /// `None` turns imports off.
    pub importer: Option<Arc<dyn SourceImporter>>,
}

/// The app and the state its background tasks share.
pub struct App {
    pub router: Router,
    pub state: AppState,
}

pub fn create_app(dependencies: AppDependencies) -> App {
    let AppDependencies {
        config,
        db,
        identity,
        music,
        catalog,
        importer,
    } = dependencies;

    let cors_options = CorsOptions {
        allow_localhost: config.environment.is_local(),
        allowed_origins: config.cors_allowed_origins.clone(),
    };
    let web = config.web_dir.as_deref().map(routes::web::files);
    let library: Arc<dyn LibraryRepository> = Arc::new(SqlxLibraryRepository::new(db.clone()));
    let playlists: Arc<dyn PlaylistRepository> = Arc::new(SqlxPlaylistRepository::new(db.clone()));
    let store: Arc<dyn MusicStore> = Arc::new(music.clone());
    let changes = Arc::new(Mutex::new(()));
    let uploads = Arc::new(UploadService::new(
        Arc::clone(&library),
        Arc::clone(&store),
        Arc::clone(&changes),
    ));
    let state = AppState {
        edits: Arc::new(EditService::new(
            Arc::clone(&library),
            Arc::clone(&store),
            Arc::clone(&changes),
        )),
        lookups: Arc::new(LookupService::new(Arc::clone(&library), catalog)),
        library: Arc::new(LibraryService::new(
            Arc::clone(&library),
            Arc::clone(&store),
            Arc::clone(&changes),
        )),
        lyrics: Arc::new(LyricsService::new(
            Arc::clone(&library),
            Arc::clone(&store),
            Arc::clone(&changes),
        )),
        history: Arc::new(HistoryService::new(
            Arc::new(SqlxHistoryRepository::new(db.clone())),
            Arc::new(identity.clone()),
        )),
        players: Arc::new(PlayerService::new(
            Arc::new(SqlxPlayerPasswordRepository::new(db.clone())),
            Arc::new(PlayerPasswords::new(&config.secret_key)),
        )),
        shares: Arc::new(ShareService::new(
            Arc::new(SqlxShareRepository::new(db.clone())),
            Arc::new(ShareTokens::new(&config.secret_key)),
            Arc::clone(&library),
            Arc::clone(&playlists),
        )),
        playlists: Arc::new(PlaylistService::new(playlists, Arc::clone(&library))),
        scans: Arc::new(ScanService::new(library, store, changes)),
        imports: Arc::new(ImportService::new(importer, Arc::clone(&uploads))),
        uploads,
        upload_slots: Arc::new(Semaphore::new(MAX_UPLOADS)),
        music,
        tickets: MediaTickets::new(&config.secret_key),
        identity,
        config: Arc::new(config),
        db,
    };

    let (router, openapi) = routes::router(&state.identity, &state.tickets).split_for_parts();
    let router = router.method_not_allowed_fallback(method_not_allowed);
    let router = match web {
        Some(files) => {
            router.fallback(move |request: Request| routes::web::serve(files.clone(), request))
        }
        None => router.fallback(not_found),
    };

    // `layer` wraps everything added before it, so the last layer is the outermost.
    #[cfg(feature = "docs")]
    let router = if state.config.environment.is_local() {
        router.merge(routes::docs::router(openapi))
    } else {
        router
    };
    #[cfg(not(feature = "docs"))]
    drop(openapi);

    let router = router
        .layer(catch_panics())
        .layer(from_fn(request_logger))
        .layer(from_fn(request_id))
        .layer(from_fn(security_headers))
        .layer(cors(cors_options))
        .with_state(state.clone());
    App { router, state }
}
