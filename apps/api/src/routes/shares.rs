//! Links to music: made and deleted by their owner, opened by whoever has one.

use axum::Json;
use axum::extract::{FromRequestParts, Request, State};
use axum::http::request::Parts;
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use homebeats_contracts::{
    ArtworkQuery, CreateShareRequest, DetailsResponse, ErrorResponse, ListResponse, ShareKind,
    ShareResponse, SharedMusicResponse, SharedTrackResponse,
};
use homebeats_core::{DomainError, Share, ShareSubject, Track};
use homebeats_middleware::{HttpError, JsonBody, PathParams, QueryParams};
use serde::Deserialize;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::config::AppState;
use crate::helpers::auth::Caller;
use crate::routes::library::serializer::{time, whole};
use crate::routes::library::{optional_id, send, send_artwork, send_download};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(shares, create_share))
        .routes(routes!(delete_share))
}

/// Routes without sign-in. [`Opened`] checks the link in each of them.
pub fn public_router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(shared))
        .routes(routes!(shared_stream))
        .routes(routes!(shared_download))
        .routes(routes!(shared_artwork))
}

/// The share behind the `link` of the query. It is not in the path, which is logged.
struct Opened(Share);

#[derive(Deserialize)]
struct LinkQuery {
    link: String,
}

impl FromRequestParts<AppState> for Opened {
    type Rejection = HttpError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let QueryParams(query) = QueryParams::<LinkQuery>::from_request_parts(parts, state).await?;
        if let Some(share) = state.shares.open(&query.link).await?
            // A disabled account shares nothing.
            && state.identity.active(share.owner).await?.is_some()
        {
            return Ok(Self(share));
        }
        Err(DomainError::forbidden("This link does not work any more.").into())
    }
}

/// The caller's links that still work, newest first.
#[utoipa::path(
    get,
    path = "/shares",
    tag = "shares",
    security(("bearerAuth" = [])),
    responses((status = OK, description = "The caller's links", body = ListResponse<ShareResponse>))
)]
async fn shares(
    State(state): State<AppState>,
    Caller(actor): Caller,
) -> Result<Json<ListResponse<ShareResponse>>, HttpError> {
    let shares = state.shares.list(actor.user_id).await?;
    Ok(Json(whole(shares, |share| serialize(&state, share))))
}

/// Makes a link that plays one track, one album, or one of the caller's playlists without an
/// account, and downloads it when `downloadable`.
#[utoipa::path(
    post,
    path = "/shares",
    tag = "shares",
    security(("bearerAuth" = [])),
    request_body = CreateShareRequest,
    responses(
        (status = CREATED, description = "The link", body = DetailsResponse<ShareResponse>),
        (status = BAD_REQUEST, description = "A link lasts 1 to 30 days", body = ErrorResponse),
        (status = NOT_FOUND, description = "No such track, album, or playlist of the caller", body = ErrorResponse)
    )
)]
async fn create_share(
    State(state): State<AppState>,
    Caller(actor): Caller,
    JsonBody(input): JsonBody<CreateShareRequest>,
) -> Result<(StatusCode, Json<DetailsResponse<ShareResponse>>), HttpError> {
    let id = optional_id("subjectId", Some(&input.subject_id))?.unwrap_or_default();
    let subject = match input.kind {
        ShareKind::Track => ShareSubject::Track(id),
        ShareKind::Album => ShareSubject::Album(id),
        ShareKind::Playlist => ShareSubject::Playlist(id),
    };
    let share = state
        .shares
        .create(actor.user_id, subject, input.days, input.downloadable)
        .await?;
    let data = serialize(&state, share);
    Ok((StatusCode::CREATED, Json(DetailsResponse { data })))
}

/// Ends a link at once.
#[utoipa::path(
    delete,
    path = "/shares/{id}",
    tag = "shares",
    security(("bearerAuth" = [])),
    params(("id" = String, Path)),
    responses(
        (status = NO_CONTENT, description = "The link does not work any more"),
        (status = NOT_FOUND, description = "No such link of the caller", body = ErrorResponse)
    )
)]
async fn delete_share(
    State(state): State<AppState>,
    Caller(actor): Caller,
    PathParams(id): PathParams<Uuid>,
) -> Result<StatusCode, HttpError> {
    state.shares.delete(actor.user_id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// What a link opens, for people without an account.
#[utoipa::path(
    get,
    path = "/shared",
    tag = "shares",
    params(("link" = String, Query, description = "The token of the link")),
    responses(
        (status = OK, description = "The music", body = DetailsResponse<SharedMusicResponse>),
        (status = FORBIDDEN, description = "The link is wrong, ended, or deleted", body = ErrorResponse)
    )
)]
async fn shared(
    State(state): State<AppState>,
    Opened(share): Opened,
) -> Result<Json<DetailsResponse<SharedMusicResponse>>, HttpError> {
    let tracks = state.shares.tracks(&share).await?;
    let data = SharedMusicResponse {
        kind: subject(&share).0,
        name: share.name,
        downloadable: share.downloadable,
        expires_at: time(share.expires_at),
        tracks: tracks.into_iter().map(shared_track).collect(),
    };
    Ok(Json(DetailsResponse { data }))
}

#[utoipa::path(
    get,
    path = "/shared/tracks/{id}/stream",
    tag = "shares",
    params(
        ("id" = String, Path),
        ("link" = String, Query, description = "The token of the link"),
        ("Range" = Option<String>, Header, description = "Part of the file")
    ),
    responses(
        (status = OK, description = "The file", content_type = "audio/*"),
        (status = PARTIAL_CONTENT, description = "The requested part", content_type = "audio/*"),
        (status = NOT_FOUND, description = "The link does not open this", body = ErrorResponse)
    )
)]
async fn shared_stream(
    State(state): State<AppState>,
    Opened(share): Opened,
    PathParams(id): PathParams<Uuid>,
    request: Request,
) -> Result<Response, HttpError> {
    let track = state.shares.track(&share, id).await?;
    Ok(send(&state, &track, request).await?)
}

/// The same file, named for saving, when the link allows it.
#[utoipa::path(
    get,
    path = "/shared/tracks/{id}/download",
    tag = "shares",
    params(
        ("id" = String, Path),
        ("link" = String, Query, description = "The token of the link"),
        ("Range" = Option<String>, Header, description = "Part of the file")
    ),
    responses(
        (status = OK, description = "The file", content_type = "audio/*"),
        (status = PARTIAL_CONTENT, description = "The requested part", content_type = "audio/*"),
        (status = FORBIDDEN, description = "The link only plays music", body = ErrorResponse),
        (status = NOT_FOUND, description = "The link does not open this", body = ErrorResponse)
    )
)]
async fn shared_download(
    State(state): State<AppState>,
    Opened(share): Opened,
    PathParams(id): PathParams<Uuid>,
    request: Request,
) -> Result<Response, HttpError> {
    if !share.downloadable {
        return Err(DomainError::forbidden("This link only plays music.").into());
    }
    let track = state.shares.track(&share, id).await?;
    Ok(send_download(&state, &track, request).await?)
}

#[utoipa::path(
    get,
    path = "/shared/tracks/{id}/artwork",
    tag = "shares",
    params(
        ("id" = String, Path),
        ArtworkQuery,
        ("link" = String, Query, description = "The token of the link")
    ),
    responses(
        (status = OK, description = "The image", content_type = "image/*"),
        (status = NOT_MODIFIED, description = "The image the client has"),
        (status = NOT_FOUND, description = "The link does not open this, or it has no cover", body = ErrorResponse)
    )
)]
async fn shared_artwork(
    State(state): State<AppState>,
    Opened(share): Opened,
    PathParams(id): PathParams<Uuid>,
    QueryParams(query): QueryParams<ArtworkQuery>,
    headers: HeaderMap,
) -> Result<Response, HttpError> {
    let track = state.shares.track(&share, id).await?;
    send_artwork(&state, track.id, query, &headers).await
}

fn subject(share: &Share) -> (ShareKind, Uuid) {
    match share.subject {
        ShareSubject::Track(id) => (ShareKind::Track, id),
        ShareSubject::Album(id) => (ShareKind::Album, id),
        ShareSubject::Playlist(id) => (ShareKind::Playlist, id),
    }
}

fn serialize(state: &AppState, share: Share) -> ShareResponse {
    let (kind, id) = subject(&share);
    ShareResponse {
        id: share.id.to_string(),
        kind,
        subject_id: id.to_string(),
        token: state.shares.token(&share),
        name: share.name,
        downloadable: share.downloadable,
        created_at: time(share.created_at),
        expires_at: time(share.expires_at),
    }
}

fn shared_track(track: Track) -> SharedTrackResponse {
    SharedTrackResponse {
        id: track.id.to_string(),
        artist: track.tags.artist_name().to_owned(),
        album: track.tags.album_title().to_owned(),
        title: track.title,
        duration_ms: track.properties.duration_ms,
        size: track.size,
    }
}

#[cfg(test)]
mod tests {
    use axum::http::Method;
    use homebeats_database::DbPool;
    use serde_json::{Value, json};

    use super::*;
    use crate::helpers::auth::testing::disable;
    use crate::helpers::testing::TestServer;

    async fn share(server: &TestServer, session: &str, kind: &str, id: &Value) -> Value {
        let request = json!({"kind": kind, "subjectId": id, "days": 7, "downloadable": true});
        let mut created = server
            .call_json(Method::POST, "/api/v1/shares", session, &request)
            .await;
        assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);
        created.body["data"].take()
    }

    /// Without a session, as the receiver.
    async fn status(server: &TestServer, share: &Value, path: &str) -> StatusCode {
        let token = share["token"].as_str().expect("a token");
        let uri = format!("/api/v1/shared{path}?link={token}");
        server.get(&uri, "").await.status
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn a_link_opens_what_was_shared_and_nothing_else(db: DbPool) {
        let server = TestServer::start(db).await;
        let admin = server.register("admin").await;
        let alice = server.register("alice").await;
        let shared = server.upload("Shared", &alice).await.body["data"].take();
        let private = server.upload("Private", &alice).await.body["data"].take();
        let shared_id = shared["id"].as_str().expect("an id");
        let private_id = private["id"].as_str().expect("an id");
        let playlist = json!({"name": "For Bob", "trackIds": [shared_id]});
        let playlist = server
            .call_json(Method::POST, "/api/v1/playlists", &alice, &playlist)
            .await;
        let playlist = &playlist.body["data"]["id"];

        let track = share(&server, &alice, "track", &shared["id"]).await;
        let list = share(&server, &alice, "playlist", playlist).await;
        for link in [&track, &list] {
            for kind in ["stream", "download"] {
                let path = format!("/tracks/{shared_id}/{kind}");
                assert_eq!(status(&server, link, &path).await, StatusCode::OK);
                let path = format!("/tracks/{private_id}/{kind}");
                assert_eq!(status(&server, link, &path).await, StatusCode::NOT_FOUND);
            }
        }
        let token = list["token"].as_str().expect("a token");
        let opened = server
            .get(&format!("/api/v1/shared?link={token}"), "")
            .await;
        assert_eq!(opened.body["data"]["name"], "For Bob");
        assert_eq!(opened.body["data"]["tracks"][0]["title"], "Shared");
        let album = share(&server, &alice, "album", &shared["albumId"]).await;
        assert_eq!(status(&server, &album, "").await, StatusCode::OK);

        let request = json!({
            "kind": "track", "subjectId": shared_id, "days": 7, "downloadable": false
        });
        let created = server
            .call_json(Method::POST, "/api/v1/shares", &alice, &request)
            .await;
        let plays = &created.body["data"];
        let path = format!("/tracks/{shared_id}/stream");
        assert_eq!(status(&server, plays, &path).await, StatusCode::OK);
        let path = format!("/tracks/{shared_id}/download");
        assert_eq!(status(&server, plays, &path).await, StatusCode::FORBIDDEN);

        // Other people can neither share the playlist nor end the link.
        let request =
            json!({"kind": "playlist", "subjectId": playlist, "days": 7, "downloadable": true});
        let refused = server
            .call_json(Method::POST, "/api/v1/shares", &admin, &request)
            .await;
        assert_eq!(refused.status, StatusCode::NOT_FOUND);
        let uri = format!("/api/v1/shares/{}", list["id"].as_str().expect("an id"));
        let refused = server.call(Method::DELETE, &uri, &admin, "").await;
        assert_eq!(refused.status, StatusCode::NOT_FOUND);

        let deleted = server.call(Method::DELETE, &uri, &alice, "").await;
        assert_eq!(deleted.status, StatusCode::NO_CONTENT);
        assert_eq!(status(&server, &list, "").await, StatusCode::FORBIDDEN);
        let left = server.get("/api/v1/shares", &alice).await;
        assert_eq!(left.body["total"], 3);

        disable(&server.identity, &admin, &alice).await;
        assert_eq!(status(&server, &track, "").await, StatusCode::FORBIDDEN);
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn a_link_ends(db: DbPool) {
        let server = TestServer::start(db.clone()).await;
        let session = server.register("alice").await;
        let track = server.upload("Song", &session).await.body["data"].take();
        for days in [0, 31] {
            let request = json!({"kind": "track", "subjectId": track["id"], "days": days, "downloadable": true});
            let refused = server
                .call_json(Method::POST, "/api/v1/shares", &session, &request)
                .await;
            assert_eq!(refused.status, StatusCode::BAD_REQUEST);
        }
        let link = share(&server, &session, "track", &track["id"]).await;
        sqlx::query("UPDATE shares SET expires_at = now()")
            .execute(&db)
            .await
            .expect("ended");
        assert_eq!(status(&server, &link, "").await, StatusCode::FORBIDDEN);
        let left = server.get("/api/v1/shares", &session).await;
        assert_eq!(left.body["total"], 0);
    }
}
