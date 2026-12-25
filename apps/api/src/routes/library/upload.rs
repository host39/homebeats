use std::time::Duration;

use axum::Json;
use axum::body::Body;
use axum::extract::State;
use axum::http::header::CONTENT_LENGTH;
use axum::http::{HeaderMap, StatusCode};
use futures_util::StreamExt;
use homebeats_contracts::{DetailsResponse, ErrorResponse, TrackResponse, UploadTrackQuery};
use homebeats_core::DomainError;
use homebeats_middleware::{HttpError, QueryParams};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::config::AppState;
use crate::helpers::auth::Caller;
use crate::routes::library::serializer;

/// Uploads have no deadline as a whole, since a large file on a slow line takes long. A client
/// that sends nothing for this long is gone.
const IDLE_LIMIT: Duration = Duration::from_secs(30);

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(upload))
}

/// Adds one music file: its bytes are the request body. The file keeps its format and is filed
/// under its tags. A file the library already has is not stored twice.
#[utoipa::path(
    post,
    path = "/tracks",
    tag = "library",
    security(("bearerAuth" = [])),
    params(UploadTrackQuery),
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses(
        (status = CREATED, description = "The new track", body = DetailsResponse<TrackResponse>),
        (status = OK, description = "The track that already has this file", body = DetailsResponse<TrackResponse>),
        (status = BAD_REQUEST, description = "The file is no readable music", body = ErrorResponse),
        (status = PAYLOAD_TOO_LARGE, description = "The file exceeds MAX_UPLOAD_MB", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "Too many uploads at once", body = ErrorResponse)
    )
)]
async fn upload(
    State(state): State<AppState>,
    Caller(actor): Caller,
    QueryParams(query): QueryParams<UploadTrackQuery>,
    headers: HeaderMap,
    body: Body,
) -> Result<(StatusCode, Json<DetailsResponse<TrackResponse>>), HttpError> {
    let limit = state.config.max_upload_bytes;
    let announced = headers.get(CONTENT_LENGTH).and_then(|length| {
        let length = length.to_str().ok()?;
        length.parse::<u64>().ok()
    });
    if announced.is_some_and(|length| length > limit) {
        return Err(too_large());
    }
    let _slot = state.upload_slots.try_acquire().map_err(|_| {
        HttpError::status(
            StatusCode::SERVICE_UNAVAILABLE,
            "Too many uploads at once. Try again in a moment.",
            "UPLOADS_BUSY",
        )
    })?;

    let mut staged = state.uploads.start().await?;
    let mut chunks = body.into_data_stream();
    let mut received = 0_u64;
    loop {
        let chunk = tokio::time::timeout(IDLE_LIMIT, chunks.next())
            .await
            .map_err(|_| {
                HttpError::status(
                    StatusCode::REQUEST_TIMEOUT,
                    "The upload stopped.",
                    "REQUEST_TIMEOUT",
                )
            })?;
        let Some(chunk) = chunk else {
            break;
        };
        let chunk = chunk.map_err(|_| DomainError::validation("The upload was cut off."))?;
        received += u64::try_from(chunk.len()).unwrap_or(u64::MAX);
        if received > limit {
            return Err(too_large());
        }
        staged.write(&chunk).await?;
    }

    let outcome = state
        .uploads
        .finish(actor, staged, &query.file_name)
        .await?;
    let status = if outcome.created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    let data = serializer::track(actor, outcome.track);
    Ok((status, Json(DetailsResponse { data })))
}

fn too_large() -> HttpError {
    HttpError::status(
        StatusCode::PAYLOAD_TOO_LARGE,
        "This file is larger than the server accepts.",
        "PAYLOAD_TOO_LARGE",
    )
}
