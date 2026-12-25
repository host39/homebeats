//! Helpers for colocated route tests.

use std::collections::VecDeque;
use std::convert::Infallible;
use std::future::ready;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, Bytes};
use axum::http::header::{AUTHORIZATION, CONTENT_TYPE};
use axum::http::request::Builder;
use axum::http::{HeaderMap, Method, Request, StatusCode};
use futures_util::{StreamExt, stream};
use homebeats_core::{
    Artwork, DomainResult, Environment, ImportRequest, LogLevel, Lyrics, LyricsSuggestion,
    MusicCatalog, RecordingQuery, ReleaseSuggestion, SourceDownload, SourceImporter, SourceItem,
    StagedUpload, TagSuggestion, TrackTags,
};
use homebeats_database::operations::migrate;
use homebeats_database::{DbConfig, DbPool, DbSsl};
use homebeats_media::MusicFolder;
use homebeats_security::SecretKey;
use http_body_util::BodyExt;
use serde_json::Value;
use tempfile::TempDir;
use tower::ServiceExt;
use uuid::Uuid;

use crate::config::{AppConfig, AppState};
use crate::helpers::auth::Identity;
use crate::helpers::auth::testing::{self as auth, config as identity_config};
use crate::{App, AppDependencies, create_app};

/// Local config whose database is unreachable (port 1), so readiness reports `down`.
pub fn config() -> AppConfig {
    AppConfig {
        environment: Environment::Local,
        host: "127.0.0.1".to_owned(),
        port: 3000,
        log_level: LogLevel::Error,
        auto_migrate: false,
        cors_allowed_origins: Vec::new(),
        db: DbConfig {
            host: "127.0.0.1".to_owned(),
            port: 1,
            database: "test".to_owned(),
            username: "postgres".to_owned(),
            password: "postgres".to_owned(),
            ssl: DbSsl::Disabled,
            pool_max: 1,
            connection_timeout: Duration::from_millis(500),
        },
        identity: identity_config(),
        secret_key: SecretKey::parse("BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc")
            .expect("valid key"),
        music_dir: std::env::temp_dir(),
        scan_interval: None,
        max_upload_bytes: 64 * 1024,
        lookups: None,
        import_program: None,
        web_dir: None,
    }
}

/// The app without Postgres: rsauth in memory and an empty music folder.
pub async fn app_with(config: AppConfig) -> Router {
    let folder = tempfile::tempdir().expect("temporary folder");
    let app = create_app(AppDependencies {
        db: homebeats_database::create_pool(&config.db),
        config,
        identity: auth::identity().await,
        music: MusicFolder::open(folder.path()).expect("opened"),
        catalog: Some(Arc::new(FakeCatalog)),
        importer: Some(Arc::new(FakeSource)),
    });
    app.router
}

pub async fn app() -> Router {
    app_with(config()).await
}

/// Finds one song and one that is private at every address.
struct FakeSource;

struct FakeDownload(VecDeque<SourceItem>);

#[async_trait]
impl SourceImporter for FakeSource {
    async fn start(&self, _request: &ImportRequest) -> DomainResult<Box<dyn SourceDownload>> {
        let song = SourceItem::File {
            title: "Found Song".to_owned(),
        };
        let private = SourceItem::Problem("Private video.".to_owned());
        Ok(Box::new(FakeDownload([song, private].into())))
    }
}

#[async_trait]
impl SourceDownload for FakeDownload {
    async fn next(&mut self) -> DomainResult<Option<SourceItem>> {
        Ok(self.0.pop_front())
    }

    async fn copy_to(&mut self, upload: &mut dyn StagedUpload) -> DomainResult<()> {
        upload.write(&homebeats_media::testing::wav(None)).await
    }
}

/// Knows one song, one release, and its cover.
struct FakeCatalog;

/// The release [`FakeCatalog`] has a cover for.
pub const RELEASE_ID: Uuid = Uuid::from_u128(1);

#[async_trait]
impl MusicCatalog for FakeCatalog {
    async fn recordings(&self, query: &RecordingQuery) -> DomainResult<Vec<TagSuggestion>> {
        Ok(vec![TagSuggestion {
            tags: TrackTags {
                title: Some(query.title.clone()),
                year: Some(1999),
                ..TrackTags::default()
            },
            duration_ms: None,
            release_id: RELEASE_ID,
        }])
    }

    async fn releases(
        &self,
        title: &str,
        artist: Option<&str>,
    ) -> DomainResult<Vec<ReleaseSuggestion>> {
        Ok(vec![ReleaseSuggestion {
            id: RELEASE_ID,
            title: title.to_owned(),
            artist: artist.unwrap_or_default().to_owned(),
            year: None,
        }])
    }

    async fn artwork(&self, release_id: Uuid) -> DomainResult<Option<Artwork>> {
        if release_id != RELEASE_ID {
            return Ok(None);
        }
        Artwork::new(homebeats_media::testing::png(200, 200)).map(Some)
    }

    async fn lyrics(&self, query: &RecordingQuery) -> DomainResult<Vec<LyricsSuggestion>> {
        Ok(vec![LyricsSuggestion {
            title: query.title.clone(),
            artist: "Artist".to_owned(),
            album: None,
            duration_ms: Some(query.duration_ms),
            lyrics: Lyrics::parse("[00:01.00] La la")?,
        }])
    }
}

/// The whole app on a throwaway database and music folder.
pub struct TestServer {
    pub router: Router,
    pub state: AppState,
    pub identity: Identity,
    pub folder: TempDir,
}

impl TestServer {
    /// `db` comes from `#[sqlx::test(migrations = false)]`.
    pub async fn start(db: DbPool) -> Self {
        migrate::prepare(&db, true).await.expect("migrated");
        let config = config();
        let identity = Identity::start(db.clone(), &config.identity)
            .await
            .expect("rsauth on Postgres");
        let folder = tempfile::tempdir().expect("temporary folder");
        let App { router, state } = create_app(AppDependencies {
            config,
            db,
            identity: identity.clone(),
            music: MusicFolder::open(folder.path()).expect("opened"),
            catalog: Some(Arc::new(FakeCatalog)),
            importer: Some(Arc::new(FakeSource)),
        });
        Self {
            router,
            state,
            identity,
            folder,
        }
    }

    pub async fn register(&self, username: &str) -> String {
        auth::register(&self.identity, username).await
    }

    pub async fn sign_in(&self, username: &str) -> String {
        auth::sign_in(&self.identity, username).await
    }

    pub async fn call(
        &self,
        method: Method,
        uri: &str,
        token: &str,
        body: impl Into<Body>,
    ) -> TestResponse {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .header(AUTHORIZATION, format!("Bearer {token}"))
            .body(body.into())
            .expect("request");
        send(self.router.clone(), request).await
    }

    pub async fn call_json(
        &self,
        method: Method,
        uri: &str,
        token: &str,
        body: &Value,
    ) -> TestResponse {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .header(AUTHORIZATION, format!("Bearer {token}"))
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .expect("request");
        send(self.router.clone(), request).await
    }

    /// Sends the headers and `first`, signs out, and only then sends `rest`. The answer must be
    /// `401`.
    pub async fn held(&self, request: Builder, token: &str, first: &[u8], rest: &[u8]) {
        let (identity, session) = (self.identity.clone(), token.to_owned());
        let rest = Bytes::copy_from_slice(rest);
        let late = async move {
            auth::sign_out(&identity, &session).await;
            Ok::<_, Infallible>(rest)
        };
        let first = ready(Ok(Bytes::copy_from_slice(first)));
        let body = Body::from_stream(stream::once(first).chain(stream::once(late)));
        let request = request.header(AUTHORIZATION, format!("Bearer {token}"));
        let answer = send(self.router.clone(), request.body(body).expect("request")).await;
        assert_eq!(answer.status, StatusCode::UNAUTHORIZED, "{}", answer.body);
        assert_eq!(answer.body["code"], "UNAUTHORIZED");
    }

    /// Another credential of the account behind `session`, as a second device would have.
    pub async fn sign_in_again(&self, session: &str) -> String {
        auth::read_token(&self.identity, session).await
    }

    pub async fn get(&self, uri: &str, token: &str) -> TestResponse {
        self.call(Method::GET, uri, token, Body::empty()).await
    }

    /// Uploads one WAV file titled `title` and returns the answer.
    pub async fn upload(&self, title: &str, token: &str) -> TestResponse {
        self.call(
            Method::POST,
            "/api/v1/tracks?fileName=song.wav",
            token,
            homebeats_media::testing::wav(Some(title)),
        )
        .await
    }
}

pub struct TestResponse {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub bytes: Bytes,
    pub body: Value,
}

pub async fn send(app: Router, request: Request<Body>) -> TestResponse {
    let response = app.oneshot(request).await.expect("infallible router");
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body")
        .to_bytes();
    TestResponse {
        status,
        headers,
        body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        bytes,
    }
}

pub async fn get(app: Router, uri: &str) -> TestResponse {
    let request = Request::builder()
        .uri(uri)
        .body(Body::empty())
        .expect("request");
    send(app, request).await
}
