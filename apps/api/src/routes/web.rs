//! The web app (`WEB_DIR`): a `GET` that no route matched gets the file at that path, or
//! `index.html`, so the app's own addresses survive a reload.

use std::path::Path;

use axum::body::Body;
use axum::extract::Request;
use axum::http::header::{CACHE_CONTROL, CONTENT_SECURITY_POLICY, CONTENT_TYPE};
use axum::http::{HeaderValue, Method};
use axum::response::{IntoResponse, Response};
use homebeats_core::DomainError;
use homebeats_middleware::{HttpError, not_found};
use tower_http::services::{ServeDir, ServeFile};

/// `'wasm-unsafe-eval'` is for the password protocol and the key vault, which are compiled to
/// WebAssembly.
const CSP: &str = "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; \
img-src 'self' blob: data:; media-src 'self' blob:; \
connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'self'; \
frame-ancestors 'none'";

/// For files whose name changes with their content.
const IMMUTABLE: &str = "public, max-age=31536000, immutable";

/// Addresses of the server. A wrong one below them is an error, not a page of the app.
const RESERVED: [&str; 4] = ["api", "health", "mcp", "rest"];

/// The files in `dir`, or their `.br` and `.gz` copies for clients that take them.
pub fn files(dir: &Path) -> ServeDir<ServeFile> {
    let index = ServeFile::new(dir.join("index.html"))
        .precompressed_br()
        .precompressed_gzip();
    ServeDir::new(dir)
        .precompressed_br()
        .precompressed_gzip()
        .fallback(index)
}

pub async fn serve(mut files: ServeDir<ServeFile>, request: Request) -> Response {
    let path = request.uri().path();
    let first = path.split('/').nth(1).unwrap_or_default();
    let hashed = first == "static";
    if RESERVED.contains(&first) || !matches!(*request.method(), Method::GET | Method::HEAD) {
        return not_found().await;
    }
    match files.try_call(request).await {
        Ok(response) => {
            let mut response = response.map(Body::new);
            let found = response.status().is_success();
            let headers = response.headers_mut();
            let html = headers
                .get(CONTENT_TYPE)
                .is_some_and(|value| value.as_bytes().starts_with(b"text/html"));
            headers.insert(CONTENT_SECURITY_POLICY, HeaderValue::from_static(CSP));
            // Every other name stays the same in the next release: `index.html`, the service worker.
            let cache = if hashed && found && !html {
                IMMUTABLE
            } else {
                "no-cache"
            };
            headers.insert(CACHE_CONTROL, HeaderValue::from_static(cache));
            response
        }
        Err(error) => {
            HttpError::from(DomainError::internal("api.web.read.failed", error)).into_response()
        }
    }
}

#[cfg(test)]
mod tests {
    use axum::Router;
    use axum::http::header::{ACCEPT_ENCODING, CONTENT_ENCODING};
    use axum::http::{HeaderMap, StatusCode};
    use http_body_util::BodyExt;
    use tempfile::TempDir;
    use tower::ServiceExt;

    use super::*;
    use crate::AppConfig;
    use crate::helpers::testing::{app_with, config};

    const INDEX: &str = "<!doctype html><title>Homebeats</title>";

    async fn bundle() -> (TempDir, Router) {
        let folder = tempfile::tempdir().expect("temporary folder");
        std::fs::create_dir(folder.path().join("static")).expect("created");
        let write = |name: &str, text: &str| {
            std::fs::write(folder.path().join(name), text).expect("written");
        };
        write("index.html", INDEX);
        write("static/app.js", "script");
        write("static/app.js.br", "brotli");
        let web_dir = Some(folder.path().to_owned());
        let app = app_with(AppConfig {
            web_dir,
            ..config()
        })
        .await;
        (folder, app)
    }

    async fn call(app: &Router, method: Method, uri: &str) -> (StatusCode, HeaderMap, String) {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .header(ACCEPT_ENCODING, "br")
            .body(Body::empty())
            .expect("request");
        let response = app.clone().oneshot(request).await.expect("infallible");
        let (parts, body) = response.into_parts();
        let bytes = body.collect().await.expect("body").to_bytes();
        let text = String::from_utf8_lossy(&bytes).into_owned();
        (parts.status, parts.headers, text)
    }

    #[tokio::test]
    async fn addresses_of_the_app_get_the_index() {
        let (_folder, app) = bundle().await;
        for uri in ["/", "/albums/1", "/static/gone.js"] {
            let (status, headers, body) = call(&app, Method::GET, uri).await;
            assert_eq!(status, StatusCode::OK, "{uri}");
            assert_eq!(body, INDEX, "{uri}");
            assert_eq!(headers[CONTENT_SECURITY_POLICY], CSP);
            assert_eq!(headers[CACHE_CONTROL], "no-cache");
        }
    }

    #[tokio::test]
    async fn files_are_sent_compressed_and_cached() {
        let (_folder, app) = bundle().await;
        let (_, headers, body) = call(&app, Method::GET, "/static/app.js").await;
        assert_eq!(body, "brotli");
        assert_eq!(headers[CONTENT_ENCODING], "br");
        assert_eq!(headers[CACHE_CONTROL], IMMUTABLE);
        assert!(
            headers[CONTENT_TYPE]
                .to_str()
                .expect("ascii")
                .contains("javascript")
        );
    }

    #[tokio::test]
    async fn addresses_of_the_server_stay_errors() {
        let (_folder, app) = bundle().await;
        for uri in ["/api/unknown", "/health/unknown", "/rest/unknown"] {
            let (status, _, body) = call(&app, Method::GET, uri).await;
            assert!(!body.starts_with("<!doctype"), "{uri}: {status}");
        }
        let (status, _, body) = call(&app, Method::POST, "/albums").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert!(body.contains("NOT_FOUND"));
    }
}
