//! Suggestions from public music databases. A person picks one and saves it with an edit.

use axum::Json;
use axum::extract::State;
use homebeats_contracts::{
    ErrorResponse, ListResponse, LyricsSuggestionResponse, ReleaseSuggestionResponse,
    TagSuggestionResponse,
};
use homebeats_middleware::{HttpError, PathParams};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::config::AppState;
use crate::routes::library::serializer;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(tag_suggestions))
        .routes(routes!(lyrics_suggestions))
        .routes(routes!(release_suggestions))
}

/// Tags of matching recordings from MusicBrainz.
#[utoipa::path(
    get,
    path = "/tracks/{id}/tag-suggestions",
    tag = "lookups",
    security(("bearerAuth" = [])),
    params(("id" = String, Path)),
    responses(
        (status = OK, description = "Best matches first", body = ListResponse<TagSuggestionResponse>),
        (status = NOT_FOUND, description = "No such track", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "Lookups are off or the database did not answer", body = ErrorResponse)
    )
)]
async fn tag_suggestions(
    State(state): State<AppState>,
    PathParams(id): PathParams<Uuid>,
) -> Result<Json<ListResponse<TagSuggestionResponse>>, HttpError> {
    let found = state.lookups.tags(id).await?;
    Ok(Json(serializer::whole(found, serializer::tag_suggestion)))
}

/// Matching lyrics from LRCLIB.
#[utoipa::path(
    get,
    path = "/tracks/{id}/lyrics-suggestions",
    tag = "lookups",
    security(("bearerAuth" = [])),
    params(("id" = String, Path)),
    responses(
        (status = OK, description = "Best matches first", body = ListResponse<LyricsSuggestionResponse>),
        (status = NOT_FOUND, description = "No such track", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "Lookups are off or the database did not answer", body = ErrorResponse)
    )
)]
async fn lyrics_suggestions(
    State(state): State<AppState>,
    PathParams(id): PathParams<Uuid>,
) -> Result<Json<ListResponse<LyricsSuggestionResponse>>, HttpError> {
    let found = state.lookups.lyrics(id).await?;
    Ok(Json(serializer::whole(
        found,
        serializer::lyrics_suggestion,
    )))
}

/// Releases on MusicBrainz whose cover may fit the album.
#[utoipa::path(
    get,
    path = "/albums/{id}/release-suggestions",
    tag = "lookups",
    security(("bearerAuth" = [])),
    params(("id" = String, Path)),
    responses(
        (status = OK, description = "Best matches first", body = ListResponse<ReleaseSuggestionResponse>),
        (status = NOT_FOUND, description = "No such album", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "Lookups are off or the database did not answer", body = ErrorResponse)
    )
)]
async fn release_suggestions(
    State(state): State<AppState>,
    PathParams(id): PathParams<Uuid>,
) -> Result<Json<ListResponse<ReleaseSuggestionResponse>>, HttpError> {
    let found = state.lookups.releases(id).await?;
    Ok(Json(serializer::whole(
        found,
        serializer::release_suggestion,
    )))
}
