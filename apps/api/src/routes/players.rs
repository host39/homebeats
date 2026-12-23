//! The generated password that Subsonic players sign in with.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use homebeats_contracts::{
    DetailsResponse, ErrorResponse, NewPlayerPasswordResponse, PlayerPasswordResponse,
};
use homebeats_middleware::HttpError;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::config::AppState;
use crate::helpers::auth::{Caller, SignedIn};
use crate::routes::library::serializer::time;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(password, create_password, delete_password))
}

/// Whether the caller has a player password. `null` without one, and when a change or recovery of
/// the account's password has ended it.
#[utoipa::path(
    get,
    path = "/player-password",
    tag = "players",
    security(("bearerAuth" = [])),
    responses((status = OK, description = "When it was made", body = DetailsResponse<Option<PlayerPasswordResponse>>))
)]
async fn password(
    State(state): State<AppState>,
    Caller(actor): Caller,
) -> Result<Json<DetailsResponse<Option<PlayerPasswordResponse>>>, HttpError> {
    let mut password = state.players.get(actor.user_id).await?;
    if let Some(made) = &password
        && state.identity.admitted(made).await?.is_none()
    {
        password = None;
    }
    let data = password.map(|password| PlayerPasswordResponse {
        username: password.username,
        created_at: time(password.created_at),
    });
    Ok(Json(DetailsResponse { data }))
}

/// Makes a new player password and shows it once. An earlier one stops working. It works
/// until the account's password changes or is recovered. An access token, which ends on a date,
/// cannot make it.
#[utoipa::path(
    post,
    path = "/player-password",
    tag = "players",
    security(("bearerAuth" = [])),
    responses(
        (status = CREATED, description = "The password", body = DetailsResponse<NewPlayerPasswordResponse>),
        (status = FORBIDDEN, description = "Asked with an access token", body = ErrorResponse)
    )
)]
async fn create_password(
    State(state): State<AppState>,
    Caller(actor): Caller,
    _: SignedIn,
) -> Result<(StatusCode, Json<DetailsResponse<NewPlayerPasswordResponse>>), HttpError> {
    let username = state.identity.username(actor.user_id).await?;
    let created = state.players.create(actor.user_id, &username).await?;
    let data = NewPlayerPasswordResponse {
        username: created.username,
        password: created.password,
        created_at: time(created.created_at),
    };
    Ok((StatusCode::CREATED, Json(DetailsResponse { data })))
}

/// Signs every player out that uses the password.
#[utoipa::path(
    delete,
    path = "/player-password",
    tag = "players",
    security(("bearerAuth" = [])),
    responses((status = NO_CONTENT, description = "No player password is left"))
)]
async fn delete_password(
    State(state): State<AppState>,
    Caller(actor): Caller,
) -> Result<StatusCode, HttpError> {
    state.players.delete(actor.user_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
