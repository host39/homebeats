use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use homebeats_contracts::{DetailsResponse, ErrorResponse, LyricsResponse, SaveLyricsRequest};
use homebeats_middleware::{HttpError, JsonBody, PathParams};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::config::AppState;
use crate::helpers::auth::Caller;
use crate::routes::library::serializer;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(lyrics, save_lyrics, delete_lyrics))
}

/// The lyrics in the `.lrc` file beside the track, or else in its tags. `null` without any.
#[utoipa::path(
    get,
    path = "/tracks/{id}/lyrics",
    tag = "library",
    security(("bearerAuth" = [])),
    params(("id" = String, Path)),
    responses(
        (status = OK, description = "The lyrics", body = DetailsResponse<Option<LyricsResponse>>),
        (status = NOT_FOUND, description = "No such track", body = ErrorResponse)
    )
)]
async fn lyrics(
    State(state): State<AppState>,
    PathParams(id): PathParams<Uuid>,
) -> Result<Json<DetailsResponse<Option<LyricsResponse>>>, HttpError> {
    let lyrics = state.lyrics.get(id).await?;
    Ok(Json(DetailsResponse {
        data: lyrics.as_ref().map(serializer::lyrics),
    }))
}

/// Writes the `.lrc` file. For managers and the person who uploaded the track.
#[utoipa::path(
    put,
    path = "/tracks/{id}/lyrics",
    tag = "library",
    security(("bearerAuth" = [])),
    params(("id" = String, Path)),
    request_body = SaveLyricsRequest,
    responses(
        (status = OK, description = "The saved lyrics", body = DetailsResponse<LyricsResponse>),
        (status = FORBIDDEN, description = "Not the caller's upload", body = ErrorResponse),
        (status = NOT_FOUND, description = "No such track", body = ErrorResponse)
    )
)]
async fn save_lyrics(
    State(state): State<AppState>,
    Caller(actor): Caller,
    PathParams(id): PathParams<Uuid>,
    JsonBody(input): JsonBody<SaveLyricsRequest>,
) -> Result<Json<DetailsResponse<LyricsResponse>>, HttpError> {
    let lyrics = state.lyrics.save(actor, id, &input.text).await?;
    Ok(Json(DetailsResponse {
        data: serializer::lyrics(&lyrics),
    }))
}

/// Deletes the `.lrc` file. Lyrics in the music file's own tags stay.
#[utoipa::path(
    delete,
    path = "/tracks/{id}/lyrics",
    tag = "library",
    security(("bearerAuth" = [])),
    params(("id" = String, Path)),
    responses(
        (status = NO_CONTENT, description = "Deleted"),
        (status = FORBIDDEN, description = "Not the caller's upload", body = ErrorResponse),
        (status = NOT_FOUND, description = "No such track", body = ErrorResponse)
    )
)]
async fn delete_lyrics(
    State(state): State<AppState>,
    Caller(actor): Caller,
    PathParams(id): PathParams<Uuid>,
) -> Result<StatusCode, HttpError> {
    state.lyrics.delete(actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
