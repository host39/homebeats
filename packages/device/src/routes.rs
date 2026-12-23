use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::{any, get, post, put};
use axum::{Json, Router};
use homebeats_contracts::{
    ChooseServerRequest, DetailsResponse, DeviceKeyResponse, DeviceResponse, Downloads,
    KeepDeviceKeyRequest, ListResponse, MediaTicketResponse, SaveFileQuery, SavedFileResponse,
};
use homebeats_core::DomainError;
use homebeats_middleware::{
    CorsOptions, HttpError, JsonBody, PathParams, QueryParams, cors, not_found,
};
use tower_http::services::ServeFile;

use crate::device::Device;
use crate::{proxy, saving};

type App = State<Arc<Device>>;
type About = Result<Json<DetailsResponse<DeviceResponse>>, HttpError>;

pub fn router(
    device: Arc<Device>,
    secret: &str,
    origins: Vec<String>,
    downloads: PathBuf,
) -> Router {
    let saving = Router::new()
        .route("/device/files", post(save_file))
        .route("/device/tracks/{id}/file", post(save_track))
        .with_state((device.clone(), downloads));
    let routes = Router::new()
        .route("/device", get(about))
        .route("/device/server", put(choose_server).delete(forget_server))
        .route("/device/downloads", put(choose_downloads))
        .route("/device/folder", post(choose_folder))
        .route("/device/key", get(key).put(keep_key).delete(forget_key))
        .route("/device/library/{*path}", get(proxy::downloaded))
        .route("/device/tracks", get(tracks))
        .route("/device/sync", post(sync))
        .route("/api/v1/media-tickets", post(ticket))
        .route("/api/v1/tracks/{id}/stream", get(stream))
        .route("/api/{*path}", any(proxy::forward))
        .with_state(device)
        .merge(saving);
    let options = CorsOptions {
        allow_localhost: false,
        allowed_origins: origins,
    };
    Router::new()
        .nest(&format!("/{secret}"), routes)
        .fallback(not_found)
        .layer(cors(options).allow_private_network(true))
}

fn describe(device: &Device) -> About {
    let data = device.describe();
    Ok(Json(DetailsResponse { data }))
}

async fn about(State(device): App) -> About {
    device.page_connected();
    describe(&device)
}

async fn choose_server(
    State(device): App,
    JsonBody(request): JsonBody<ChooseServerRequest>,
) -> About {
    device.choose_server(&request.address).await?;
    describe(&device)
}

async fn forget_server(State(device): App) -> About {
    device.forget_server()?;
    describe(&device)
}

async fn choose_downloads(State(device): App, JsonBody(downloads): JsonBody<Downloads>) -> About {
    device.choose_downloads(downloads)?;
    describe(&device)
}

async fn choose_folder(State(device): App) -> About {
    device.choose_folder().await?;
    describe(&device)
}

/// The ids of the tracks that play without a connection.
async fn tracks(State(device): App) -> Json<ListResponse<String>> {
    let library = device.library();
    let tracks = library.map(|library| library.ready()).unwrap_or_default();
    let items: Vec<String> = tracks.into_iter().map(|track| track.id).collect();
    let total = items.len() as u64;
    Json(ListResponse { items, total })
}

async fn sync(State(device): App) -> About {
    device.changed();
    describe(&device)
}

async fn key(State(device): App) -> Result<Json<DetailsResponse<DeviceKeyResponse>>, HttpError> {
    let key = device.key().await?;
    let data = DeviceKeyResponse { key };
    Ok(Json(DetailsResponse { data }))
}

async fn keep_key(
    State(device): App,
    JsonBody(request): JsonBody<KeepDeviceKeyRequest>,
) -> StatusCode {
    device.keep_key(&request.key);
    StatusCode::NO_CONTENT
}

async fn forget_key(State(device): App) -> StatusCode {
    device.forget_key(device.account());
    StatusCode::NO_CONTENT
}

type Saving = State<(Arc<Device>, PathBuf)>;
type Saved = Result<Json<DetailsResponse<SavedFileResponse>>, HttpError>;

fn saved(device: &Device, path: &Path) -> Saved {
    let path = device.show(path);
    let data = SavedFileResponse { path };
    Ok(Json(DetailsResponse { data }))
}

async fn save_file(
    State((device, downloads)): Saving,
    QueryParams(query): QueryParams<SaveFileQuery>,
    body: Body,
) -> Saved {
    saved(&device, &saving::save(&downloads, &query.name, body).await?)
}

async fn save_track(
    State((device, downloads)): Saving,
    PathParams(id): PathParams<String>,
) -> Saved {
    saved(
        &device,
        &saving::save_track(&device, &downloads, &id).await?,
    )
}

/// The page's address already holds a secret, and `forward` signs in with the session. The page
/// must not lose its ticket when the server is out of reach.
async fn ticket() -> (StatusCode, Json<DetailsResponse<MediaTicketResponse>>) {
    let data = MediaTicketResponse {
        ticket: "device".to_owned(),
        expires_at: "9999-01-01T00:00:00Z".to_owned(),
    };
    (StatusCode::CREATED, Json(DetailsResponse { data }))
}

/// Plays the copy on this device, or else from the server.
async fn stream(
    State(device): App,
    PathParams(id): PathParams<String>,
    request: Request,
) -> Result<Response, HttpError> {
    let copy = device.library().and_then(|library| {
        let content_type = library.track(&id)?.content_type.parse().ok()?;
        Some((library.file(&id)?, content_type))
    });
    let Some((file, content_type)) = copy else {
        return proxy::forward(State(device), request).await;
    };
    let mut file = ServeFile::new_with_mime(file, &content_type);
    let sent = file.try_call(request).await;
    Ok(sent
        .map_err(|error| DomainError::internal("device.copy.read.failed", error))?
        .map(Body::new))
}
