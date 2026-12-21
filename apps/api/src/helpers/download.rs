use axum::http::HeaderValue;
use homebeats_core::{DomainError, DomainResult};
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};

/// `Content-Disposition` that saves the response as `name`.
pub fn attachment(name: &str) -> DomainResult<HeaderValue> {
    let name = utf8_percent_encode(name, NON_ALPHANUMERIC);
    HeaderValue::from_str(&format!("attachment; filename*=UTF-8''{name}"))
        .map_err(|error| DomainError::internal("api.download.name.invalid", error))
}
