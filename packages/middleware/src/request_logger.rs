//! One structured log line per request. It names the route, such as `/api/v1/tracks/{id}/stream`,
//! and never the address: that would record which music was played and when, or carry tokens.

use std::time::Instant;

use axum::extract::{MatchedPath, Request};
use axum::middleware::Next;
use axum::response::Response;

use crate::request_id;

/// Stands for requests that no route matched, such as those for files of the web app.
const UNMATCHED: &str = "unmatched";

pub async fn request_logger(request: Request, next: Next) -> Response {
    let method = request.method().to_string();
    let route = request.extensions().get::<MatchedPath>().cloned();
    let start = Instant::now();

    let response = next.run(request).await;

    let duration_ms = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
    let status = response.status().as_u16();
    let request_id = request_id::current();
    let request_id = request_id.as_deref();
    let route = route.as_ref().map_or(UNMATCHED, MatchedPath::as_str);

    match status {
        413 => tracing::warn!(
            method,
            route,
            status,
            duration_ms,
            request_id,
            "middleware.http.body-too-large"
        ),
        500.. => tracing::error!(
            method,
            route,
            status,
            duration_ms,
            request_id,
            "middleware.http.failed"
        ),
        400.. => tracing::warn!(
            method,
            route,
            status,
            duration_ms,
            request_id,
            "middleware.http.client-error"
        ),
        _ => tracing::info!(
            method,
            route,
            status,
            duration_ms,
            request_id,
            "middleware.http.ok"
        ),
    }

    response
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::sync::{Arc, Mutex, PoisonError};

    use axum::Router;
    use axum::body::Body;
    use axum::middleware::from_fn;
    use axum::routing::get;
    use homebeats_core::DomainError;
    use tower::ServiceExt;
    use tracing_subscriber::fmt::MakeWriter;

    use super::*;
    use crate::error_handler::{HttpError, not_found};

    const TRACK: &str = "0198f000-0000-7000-8000-000000000001";

    /// Everything that was logged.
    #[derive(Clone, Default)]
    struct Lines(Arc<Mutex<Vec<u8>>>);

    impl io::Write for Lines {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .write(bytes)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    impl<'a> MakeWriter<'a> for Lines {
        type Writer = Self;

        fn make_writer(&'a self) -> Self {
            self.clone()
        }
    }

    impl Lines {
        fn text(&self) -> String {
            let bytes = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            String::from_utf8_lossy(&bytes).into_owned()
        }
    }

    async fn missing() -> HttpError {
        DomainError::not_found("Track", TRACK).into()
    }

    /// What the log says about a request for `uri`.
    async fn logged(uri: String) -> String {
        let lines = Lines::default();
        let subscriber = tracing_subscriber::fmt()
            .with_writer(lines.clone())
            .with_ansi(false)
            .finish();
        let guard = tracing::subscriber::set_default(subscriber);
        let tracks = Router::new()
            .route("/tracks/{id}/stream", get(|| async { "music" }))
            .route("/tracks/{id}/download", get(missing));
        let app = Router::new()
            .nest("/api/v1", tracks)
            .fallback(not_found)
            .layer(from_fn(request_logger));
        let request = Request::builder().uri(uri).body(Body::empty());
        app.oneshot(request.expect("request"))
            .await
            .expect("infallible");
        drop(guard);
        lines.text()
    }

    #[tokio::test]
    async fn names_the_route_and_not_the_track() {
        let log = logged(format!("/api/v1/tracks/{TRACK}/stream?ticket=secret")).await;
        assert!(log.contains("/api/v1/tracks/{id}/stream"), "{log}");
        assert!(!log.contains(TRACK) && !log.contains("secret"), "{log}");
    }

    #[tokio::test]
    async fn a_failed_request_names_no_track() {
        let log = logged(format!("/api/v1/tracks/{TRACK}/download")).await;
        assert!(log.contains("/api/v1/tracks/{id}/download"), "{log}");
        assert!(log.contains("ENTITY_NOT_FOUND"), "{log}");
        assert!(!log.contains(TRACK), "{log}");
    }

    #[tokio::test]
    async fn an_unknown_address_is_not_repeated() {
        let log = logged(format!("/api/v1/{TRACK}")).await;
        assert!(log.contains("unmatched"), "{log}");
        assert!(!log.contains(TRACK), "{log}");
    }
}
