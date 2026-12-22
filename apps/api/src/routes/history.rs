//! Play histories, which only the listener's devices can read.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use homebeats_contracts::{
    ChapterResponse, ChapterVersionResponse, DeleteChapterQuery, DetailsResponse, ErrorResponse,
    ListResponse, SaveChapterRequest,
};
use homebeats_core::{DomainError, NewChapter};
use homebeats_middleware::{HttpError, JsonBody, PathParams, QueryParams};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::config::AppState;
use crate::helpers::auth::Caller;
use crate::routes::library::optional_id;
use crate::routes::library::serializer::whole;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(chapters))
        .routes(routes!(chapter, save_chapter, delete_chapter))
}

/// The caller's encrypted chapters, without their content.
#[utoipa::path(
    get,
    path = "/history",
    tag = "history",
    security(("bearerAuth" = [])),
    responses((status = OK, description = "Every chapter", body = ListResponse<ChapterVersionResponse>))
)]
async fn chapters(
    State(state): State<AppState>,
    Caller(actor): Caller,
) -> Result<Json<ListResponse<ChapterVersionResponse>>, HttpError> {
    let chapters = state.history.list(actor.user_id).await?;
    Ok(Json(whole(chapters, |chapter| ChapterVersionResponse {
        id: chapter.id.to_string(),
        version: chapter.version.to_string(),
        kid: chapter.kid,
    })))
}

#[utoipa::path(
    get,
    path = "/history/{id}",
    tag = "history",
    security(("bearerAuth" = [])),
    params(("id" = String, Path)),
    responses(
        (status = OK, description = "The encrypted plays", body = DetailsResponse<ChapterResponse>),
        (status = NOT_FOUND, description = "No such chapter of the caller", body = ErrorResponse)
    )
)]
async fn chapter(
    State(state): State<AppState>,
    Caller(actor): Caller,
    PathParams(id): PathParams<Uuid>,
) -> Result<Json<DetailsResponse<ChapterResponse>>, HttpError> {
    let chapter = state.history.get(actor.user_id, id).await?;
    let data = ChapterResponse {
        id: chapter.id.to_string(),
        version: chapter.version.to_string(),
        kid: chapter.kid,
        sealed: chapter.sealed,
    };
    Ok(Json(DetailsResponse { data }))
}

/// Writes a chapter that the caller's device encrypted with the account's current key.
#[utoipa::path(
    put,
    path = "/history/{id}",
    tag = "history",
    security(("bearerAuth" = [])),
    params(("id" = String, Path, description = "Chosen by the device")),
    request_body = SaveChapterRequest,
    responses(
        (status = OK, description = "The new version", body = DetailsResponse<ChapterVersionResponse>),
        (status = BAD_REQUEST, description = "The chapter is not encrypted, or too large", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "Another device was faster, the key is not the current one, or encryption is off", body = ErrorResponse)
    )
)]
async fn save_chapter(
    State(state): State<AppState>,
    Caller(actor): Caller,
    PathParams(id): PathParams<Uuid>,
    JsonBody(input): JsonBody<SaveChapterRequest>,
) -> Result<Json<DetailsResponse<ChapterVersionResponse>>, HttpError> {
    let chapter = NewChapter {
        id,
        replaces: optional_id("replaces", input.replaces.as_deref())?,
        kid: input.kid,
        sealed: input.sealed,
    };
    let version = state.history.save(actor.user_id, &chapter).await?;
    let data = ChapterVersionResponse {
        id: id.to_string(),
        version: version.to_string(),
        kid: chapter.kid,
    };
    Ok(Json(DetailsResponse { data }))
}

#[utoipa::path(
    delete,
    path = "/history/{id}",
    tag = "history",
    security(("bearerAuth" = [])),
    params(("id" = String, Path), DeleteChapterQuery),
    responses(
        (status = NO_CONTENT, description = "The chapter is gone"),
        (status = UNPROCESSABLE_ENTITY, description = "Another device changed or deleted it", body = ErrorResponse)
    )
)]
async fn delete_chapter(
    State(state): State<AppState>,
    Caller(actor): Caller,
    PathParams(id): PathParams<Uuid>,
    QueryParams(query): QueryParams<DeleteChapterQuery>,
) -> Result<StatusCode, HttpError> {
    let version = query
        .version
        .parse()
        .map_err(|_| DomainError::validation("The version is not valid.").with_field("version"))?;
    state.history.delete(actor.user_id, id, version).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use axum::http::Method;
    use homebeats_core::MAX_SEALED_BYTES;
    use homebeats_database::DbPool;
    use serde_json::{Value, json};

    use super::*;
    use crate::helpers::auth::testing::new_vault;
    use crate::helpers::testing::{TestResponse, TestServer};

    /// Turns encryption on and returns the id of the key.
    async fn encrypt(server: &TestServer, session: &str) -> String {
        let vault = new_vault();
        let created = server
            .call_json(Method::POST, "/api/auth/vault", session, &vault)
            .await;
        assert!(created.status.is_success(), "{}", created.body);
        vault["kid"].as_str().expect("a key id").to_owned()
    }

    async fn save(
        server: &TestServer,
        session: &str,
        id: Uuid,
        replaces: &Value,
        kid: &str,
    ) -> TestResponse {
        let body = json!({"replaces": replaces, "kid": kid, "sealed": "c2VhbGVk"});
        server
            .call_json(
                Method::PUT,
                &format!("/api/v1/history/{id}"),
                session,
                &body,
            )
            .await
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn two_devices_never_overwrite_each_other(db: DbPool) {
        let server = TestServer::start(db).await;
        let alice = server.register("alice").await;
        let kid = encrypt(&server, &alice).await;
        let id = Uuid::new_v4();

        let first = save(&server, &alice, id, &Value::Null, &kid).await;
        assert_eq!(first.status, StatusCode::OK, "{}", first.body);
        let first = &first.body["data"]["version"];
        let second = save(&server, &alice, id, first, &kid).await;
        let second = &second.body["data"]["version"];
        assert_ne!(first, second);
        for stale in [&Value::Null, first] {
            let refused = save(&server, &alice, id, stale, &kid).await;
            assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
            assert_eq!(refused.body["code"], "HISTORY_CONFLICT");
        }
        let uri = |version: &Value| {
            let version = version.as_str().expect("a version");
            format!("/api/v1/history/{id}?version={version}")
        };
        let refused = server.call(Method::DELETE, &uri(first), &alice, "").await;
        assert_eq!(refused.body["code"], "HISTORY_CONFLICT");

        let read = server.get(&format!("/api/v1/history/{id}"), &alice).await;
        assert_eq!(read.body["data"]["sealed"], "c2VhbGVk");
        let deleted = server.call(Method::DELETE, &uri(second), &alice, "").await;
        assert_eq!(deleted.status, StatusCode::NO_CONTENT);
        let list = server.get("/api/v1/history", &alice).await;
        assert_eq!(list.body, json!({"items": [], "total": 0}));
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn only_the_current_key_writes_and_only_the_owner_reads(db: DbPool) {
        let server = TestServer::start(db).await;
        let alice = server.register("alice").await;
        let bob = server.register("bob").await;
        let id = Uuid::new_v4();

        let refused = save(&server, &alice, id, &Value::Null, "any").await;
        assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(refused.body["code"], "ENCRYPTION_OFF");
        let kid = encrypt(&server, &alice).await;
        let refused = save(&server, &alice, id, &Value::Null, "another").await;
        assert_eq!(refused.body["code"], "ENCRYPTION_KEY_REPLACED");
        let saved = save(&server, &alice, id, &Value::Null, &kid).await;
        assert_eq!(saved.status, StatusCode::OK, "{}", saved.body);

        let other = server.get(&format!("/api/v1/history/{id}"), &bob).await;
        assert_eq!(other.status, StatusCode::NOT_FOUND);
        let version = saved.body["data"]["version"].as_str().expect("a version");
        let uri = format!("/api/v1/history/{id}?version={version}");
        let refused = server.call(Method::DELETE, &uri, &bob, "").await;
        assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
        // An id says nothing about another account's chapters.
        let own = encrypt(&server, &bob).await;
        let saved = save(&server, &bob, id, &Value::Null, &own).await;
        assert_eq!(saved.status, StatusCode::OK, "{}", saved.body);
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn readable_and_oversized_chapters_are_refused(db: DbPool) {
        let server = TestServer::start(db).await;
        let alice = server.register("alice").await;
        let kid = encrypt(&server, &alice).await;
        let uri = format!("/api/v1/history/{}", Uuid::new_v4());
        let readable = json!([{"title": "A Song"}]).to_string();
        for sealed in [String::new(), readable, "a".repeat(MAX_SEALED_BYTES + 1)] {
            let body = json!({"replaces": null, "kid": kid, "sealed": sealed});
            let refused = server.call_json(Method::PUT, &uri, &alice, &body).await;
            assert_eq!(refused.status, StatusCode::BAD_REQUEST);
            assert_eq!(refused.body["field"], "sealed");
        }
    }
}
