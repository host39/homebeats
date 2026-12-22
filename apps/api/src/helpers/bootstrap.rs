//! The composition root prepares the schema and the music folder before building the HTTP app.

use axum::Router;
use homebeats_core::BoxError;
use homebeats_database::operations::migrate;
use homebeats_database::{DbPool, Env};
use homebeats_logger::LoggerOptions;
use homebeats_media::MusicFolder;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

use crate::config::AppConfig;
use crate::helpers::auth::Identity;
use crate::helpers::library::keep_scanning;
use crate::{App, AppDependencies, create_app};

pub struct ApiContext {
    pub config: AppConfig,
    pub app: Router,
    db: DbPool,
    shutdown: CancellationToken,
    tasks: TaskTracker,
}

impl ApiContext {
    /// Builds the context from the process environment. Must run inside a Tokio runtime.
    pub async fn create() -> Result<Self, BoxError> {
        let config = AppConfig::parse(&Env::load())?;
        homebeats_logger::init(LoggerOptions {
            environment: config.environment,
            level: config.log_level,
        })?;

        let music = MusicFolder::open(&config.music_dir)?;
        let catalog = config.catalog()?;
        let importer = config.importer()?;
        let db = homebeats_database::create_pool(&config.db);
        migrate::prepare(&db, config.auto_migrate).await?;
        let identity = Identity::start(db.clone(), &config.identity).await?;
        let App { router, state } = create_app(AppDependencies {
            config: config.clone(),
            db: db.clone(),
            identity: identity.clone(),
            music,
            catalog,
            importer,
        });

        let shutdown = CancellationToken::new();
        let tasks = TaskTracker::new();
        tasks.spawn(identity.purge(shutdown.clone()));
        tasks.spawn(keep_scanning(
            state.scans,
            config.scan_interval,
            shutdown.clone(),
        ));
        Ok(Self {
            config,
            app: router,
            db,
            shutdown,
            tasks,
        })
    }

    /// Ends the background tasks and releases the database. Call once the server has stopped.
    pub async fn close(self) {
        self.shutdown.cancel();
        self.tasks.close();
        self.tasks.wait().await;
        self.db.close().await;
    }
}
