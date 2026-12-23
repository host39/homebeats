//! Passes the page's requests on to the server.

use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::header::{
    ACCEPT, ACCEPT_ENCODING, ACCEPT_RANGES, AUTHORIZATION, CACHE_CONTROL, CONTENT_DISPOSITION,
    CONTENT_ENCODING, CONTENT_LENGTH, CONTENT_RANGE, CONTENT_TYPE, ETAG, IF_MODIFIED_SINCE,
    IF_NONE_MATCH, IF_RANGE, LAST_MODIFIED, RANGE, RETRY_AFTER,
};
use axum::http::{HeaderMap, HeaderName, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use homebeats_core::DomainError;
use homebeats_middleware::{HttpError, PathParams, REQUEST_ID_HEADER};
use homebeats_offline::OfflineLibrary;
use serde_json::Value;
use tokio::time::timeout;
use tower::ServiceExt;

use crate::device::Device;
use crate::offline;

const ME: &str = "/api/auth/me";
const LOGOUT: &str = "/api/auth/logout";
const V1: &str = "/api/v1";
/// Until an answer to a reading request starts. Lookups in public databases are the slowest.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(40);

const REQUEST_HEADERS: [HeaderName; 11] = [
    ACCEPT,
    ACCEPT_ENCODING,
    AUTHORIZATION,
    CONTENT_LENGTH,
    CONTENT_TYPE,
    IF_MODIFIED_SINCE,
    IF_NONE_MATCH,
    IF_RANGE,
    RANGE,
    HeaderName::from_static("user-agent"),
    REQUEST_ID_HEADER,
];
const RESPONSE_HEADERS: [HeaderName; 12] = [
    ACCEPT_RANGES,
    CACHE_CONTROL,
    CONTENT_DISPOSITION,
    CONTENT_ENCODING,
    CONTENT_LENGTH,
    CONTENT_RANGE,
    CONTENT_TYPE,
    ETAG,
    LAST_MODIFIED,
    RETRY_AFTER,
    HeaderName::from_static("vary"),
    REQUEST_ID_HEADER,
];

/// The answer to what only the server can do.
pub fn offline() -> HttpError {
    HttpError::status(
        StatusCode::SERVICE_UNAVAILABLE,
        "The server is out of reach. Try again when you are connected.",
        "OFFLINE",
    )
}

fn pick(from: &HeaderMap, names: &[HeaderName]) -> HeaderMap {
    let picked = names
        .iter()
        .filter_map(|name| Some((name.clone(), from.get(name)?.clone())));
    picked.collect()
}

/// The path and query without the page's ticket, and whether there was one.
fn target(uri: &Uri) -> (String, bool) {
    let all: Vec<&str> = uri.query().unwrap_or_default().split('&').collect();
    let is_ticket = |part: &&str| part.starts_with("ticket=");
    let kept: Vec<&str> = all
        .iter()
        .copied()
        .filter(|part| !is_ticket(part))
        .collect();
    let mark = if kept.concat().is_empty() { "" } else { "?" };
    let target = format!("{}{mark}{}", uri.path(), kept.join("&"));
    (target, kept.len() < all.len())
}

fn bearer(headers: &HeaderMap) -> Option<&str> {
    let value = headers.get(AUTHORIZATION)?.to_str().ok()?;
    value.strip_prefix("Bearer ")
}

pub async fn forward(
    State(device): State<Arc<Device>>,
    request: Request,
) -> Result<Response, HttpError> {
    if let Some(token) = bearer(request.headers()) {
        device.remember_token(token);
    }
    let (method, uri) = (request.method().clone(), request.uri().clone());
    let reads = matches!(method, Method::GET | Method::HEAD);
    if reads && !device.is_online() {
        return answer(&device, request).await;
    }
    // The body can only be sent once, so the copy for an answer from here has none.
    let mut copy = Request::new(Body::empty());
    *copy.uri_mut() = uri.clone();
    *copy.headers_mut() = request.headers().clone();
    let sent = send(&device, request, reads).await;
    if uri.path() == LOGOUT {
        device.signed_out()?;
    }
    match sent? {
        Some(response) if reads && uri.path() == ME => remember(&device, response).await,
        Some(response) => {
            if !reads && response.status().is_success() && uri.path().starts_with(V1) {
                device.changed();
            }
            Ok(pass_on(response))
        }
        None if reads => answer(&device, copy).await,
        None => Err(offline()),
    }
}

/// `None` when the server cannot be reached.
async fn send(
    device: &Device,
    request: Request,
    reads: bool,
) -> Result<Option<reqwest::Response>, HttpError> {
    let server = device.server().ok_or_else(offline)?;
    let (target, had_ticket) = target(request.uri());
    let headers = pick(request.headers(), &REQUEST_HEADERS);
    let method = request.method().clone();
    let mut upstream = device
        .http
        .request(method, format!("{server}{target}"))
        .headers(headers);
    if had_ticket && let Some(token) = device.token() {
        upstream = upstream.bearer_auth(token);
    }
    let result = if reads {
        // A phone that changed its network may wait for an answer that never comes.
        match timeout(ANSWER_TIMEOUT, upstream.send()).await {
            Ok(result) => result,
            Err(_) => {
                device.set_online(false);
                return Ok(None);
            }
        }
    } else {
        let body = reqwest::Body::wrap_stream(request.into_body().into_data_stream());
        upstream.body(body).send().await
    };
    match result {
        // A proxy in front of a server that is down.
        Ok(response) if is_gone(response.status()) => {
            device.set_online(false);
            Ok(None)
        }
        Ok(response) => {
            device.set_online(true);
            Ok(Some(response))
        }
        Err(error) if reads || error.is_connect() => {
            tracing::info!(error = %error.without_url(), "device.server.unreachable");
            device.set_online(false);
            Ok(None)
        }
        Err(error) => {
            let error = error.without_url();
            Err(DomainError::internal("device.request.failed", error).into())
        }
    }
}

fn is_gone(status: StatusCode) -> bool {
    matches!(
        status,
        StatusCode::BAD_GATEWAY | StatusCode::GATEWAY_TIMEOUT
    )
}

fn pass_on(response: reqwest::Response) -> Response {
    let (status, headers) = (
        response.status(),
        pick(response.headers(), &RESPONSE_HEADERS),
    );
    let body = Body::from_stream(response.bytes_stream());
    (status, headers, body).into_response()
}

/// Keeps who is signed in, for the next start without a connection.
async fn remember(device: &Device, response: reqwest::Response) -> Result<Response, HttpError> {
    if !response.status().is_success() {
        return Ok(pass_on(response));
    }
    let me: Value = response
        .json()
        .await
        .map_err(|error| DomainError::internal("device.account.invalid", error.without_url()))?;
    device.signed_in(me.clone())?;
    Ok(axum::Json(me).into_response())
}

/// Answers from this device, for the person who was signed in.
async fn answer(device: &Device, request: Request) -> Result<Response, HttpError> {
    let known = bearer(request.headers()).is_some() || target(request.uri()).1;
    let (Some(me), Some(library), true) = (device.me(), device.library(), known) else {
        return Err(offline());
    };
    if request.uri().path() == ME {
        return Ok(axum::Json(me).into_response());
    }
    let Some(path) = request.uri().path().strip_prefix(V1) else {
        return Err(offline());
    };
    read(library, path, request.uri()).await
}

/// Answers a reading route of the server at `path` with what is on this device.
async fn read(library: Arc<OfflineLibrary>, path: &str, uri: &Uri) -> Result<Response, HttpError> {
    let target = target(uri).0;
    let query = target.split_once('?').map(|(_, query)| query);
    let uri = query.map_or_else(|| path.to_owned(), |query| format!("{path}?{query}"));
    let request = Request::get(uri).body(Body::empty());
    let request =
        request.map_err(|error| DomainError::internal("device.request.invalid", error))?;
    let answer = offline::router(library).oneshot(request).await;
    Ok(answer.into_response())
}

/// The library as it is on this device, also while the server is in reach.
pub async fn downloaded(
    State(device): State<Arc<Device>>,
    PathParams(path): PathParams<String>,
    request: Request,
) -> Result<Response, HttpError> {
    let library = device.library().ok_or_else(offline)?;
    read(library, &format!("/{path}"), request.uri()).await
}
