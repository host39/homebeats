//! The composition root prepares the schema before building the HTTP app.

use axum::Router;
use homebeats_core::BoxError;
use homebeats_database::operations::migrate;
use homebeats_database::{DbPool, Env};
use homebeats_logger::LoggerOptions;

use crate::config::AppConfig;
use crate::{AppDependencies, create_app};

pub struct ApiContext {
    pub config: AppConfig,
    pub app: Router,
    pub db: DbPool,
}

impl ApiContext {
    /// Builds the context from the process environment. Must run inside a Tokio runtime.
    pub async fn create() -> Result<Self, BoxError> {
        let config = AppConfig::parse(&Env::load())?;
        homebeats_logger::init(LoggerOptions {
            environment: config.environment,
            level: config.log_level,
        })?;

        let db = homebeats_database::create_pool(&config.db);
        migrate::prepare(&db, config.auto_migrate).await?;
        let app = create_app(AppDependencies {
            config: config.clone(),
            db: db.clone(),
            token_verifier: None,
        });

        Ok(Self { config, app, db })
    }
}
