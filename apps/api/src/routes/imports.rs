//! Imports from websites, for servers whose operator set up yt-dlp.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use homebeats_contracts::{
    DetailsResponse, ErrorResponse, ImportItemResponse, ImportItemStatus, ImportResponse,
    ImportStatus, ListResponse, StartImportRequest,
};
use homebeats_core::{ImportItem, ImportJob, ImportOutcome, ImportRequest, ImportState};
use homebeats_middleware::{HttpError, JsonBody, PathParams};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::config::AppState;
use crate::helpers::auth::Caller;
use crate::routes::library::serializer::{time, whole};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(imports, start_import))
        .routes(routes!(import, cancel_import))
}

/// The caller's imports since the server started, newest first.
#[utoipa::path(
    get,
    path = "/imports",
    tag = "imports",
    security(("bearerAuth" = [])),
    responses((status = OK, description = "The caller's imports", body = ListResponse<ImportResponse>))
)]
async fn imports(
    State(state): State<AppState>,
    Caller(actor): Caller,
) -> Json<ListResponse<ImportResponse>> {
    Json(whole(state.imports.list(actor), serialize))
}

/// Starts an import and answers at once. Read it again to see how far it is.
#[utoipa::path(
    post,
    path = "/imports",
    tag = "imports",
    security(("bearerAuth" = [])),
    request_body = StartImportRequest,
    responses(
        (status = ACCEPTED, description = "The import", body = DetailsResponse<ImportResponse>),
        (status = BAD_REQUEST, description = "Not a web address", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "Imports are off, or too many wait", body = ErrorResponse)
    )
)]
async fn start_import(
    State(state): State<AppState>,
    Caller(actor): Caller,
    JsonBody(input): JsonBody<StartImportRequest>,
) -> Result<(StatusCode, Json<DetailsResponse<ImportResponse>>), HttpError> {
    let request = ImportRequest::new(&input.address, input.whole_list)?;
    let job = state.imports.add(actor, request)?;
    let id = job.id;
    tokio::spawn(async move {
        if let Err(error) = state.imports.run(id).await {
            let source = std::error::Error::source(&error).map(ToString::to_string);
            tracing::error!(error = %error, source, "api.import.failed");
        }
    });
    let data = serialize(job);
    Ok((StatusCode::ACCEPTED, Json(DetailsResponse { data })))
}

#[utoipa::path(
    get,
    path = "/imports/{id}",
    tag = "imports",
    security(("bearerAuth" = [])),
    params(("id" = String, Path)),
    responses(
        (status = OK, description = "The import so far", body = DetailsResponse<ImportResponse>),
        (status = NOT_FOUND, description = "No such import of the caller", body = ErrorResponse)
    )
)]
async fn import(
    State(state): State<AppState>,
    Caller(actor): Caller,
    PathParams(id): PathParams<Uuid>,
) -> Result<Json<DetailsResponse<ImportResponse>>, HttpError> {
    let job = state.imports.get(actor, id)?;
    Ok(Json(DetailsResponse {
        data: serialize(job),
    }))
}

/// Stops an import. Tracks it already added stay.
#[utoipa::path(
    delete,
    path = "/imports/{id}",
    tag = "imports",
    security(("bearerAuth" = [])),
    params(("id" = String, Path)),
    responses(
        (status = NO_CONTENT, description = "It does not run any more"),
        (status = NOT_FOUND, description = "No such import of the caller", body = ErrorResponse)
    )
)]
async fn cancel_import(
    State(state): State<AppState>,
    Caller(actor): Caller,
    PathParams(id): PathParams<Uuid>,
) -> Result<StatusCode, HttpError> {
    state.imports.cancel(actor, id)?;
    Ok(StatusCode::NO_CONTENT)
}

fn serialize(job: ImportJob) -> ImportResponse {
    ImportResponse {
        id: job.id.to_string(),
        address: job.request.address,
        whole_list: job.request.whole_list,
        status: match job.state {
            ImportState::Waiting => ImportStatus::Waiting,
            ImportState::Running => ImportStatus::Running,
            ImportState::Done => ImportStatus::Done,
            ImportState::Failed => ImportStatus::Failed,
            ImportState::Canceled => ImportStatus::Canceled,
        },
        items: job.items.into_iter().map(item).collect(),
        problem: job.problem,
        created_at: time(job.created_at),
    }
}

fn item(item: ImportItem) -> ImportItemResponse {
    let (status, track_id, problem) = match item.outcome {
        ImportOutcome::Added(id) => (ImportItemStatus::Added, Some(id), None),
        ImportOutcome::Known(id) => (ImportItemStatus::Known, Some(id), None),
        ImportOutcome::Failed(problem) => (ImportItemStatus::Failed, None, Some(problem)),
    };
    ImportItemResponse {
        title: item.title,
        status,
        track_id: track_id.map(|id| id.to_string()),
        problem,
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use axum::http::Method;
    use homebeats_database::DbPool;
    use serde_json::{Value, json};

    use super::*;
    use crate::helpers::testing::TestServer;

    async fn finished(server: &TestServer, session: &str, uri: &str) -> Value {
        for _ in 0..100 {
            let mut job = server.get(uri, session).await.body["data"].take();
            if job["status"] != "waiting" && job["status"] != "running" {
                return job.take();
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        panic!("the import did not end");
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn an_import_adds_tracks_and_tells_how_it_went(db: DbPool) {
        let server = TestServer::start(db).await;
        let session = server.register("alice").await;
        let library = server.get("/api/v1/library", &session).await;
        assert_eq!(library.body["data"]["importsAvailable"], true);

        let uri = "/api/v1/imports";
        let request = json!({"address": "https://example.com/album", "wholeList": true});
        let started = server
            .call_json(Method::POST, uri, &session, &request)
            .await;
        assert_eq!(started.status, StatusCode::ACCEPTED, "{}", started.body);
        let id = started.body["data"]["id"].as_str().expect("an id");
        let job = finished(&server, &session, &format!("{uri}/{id}")).await;
        assert_eq!(job["status"], "done");
        assert_eq!(job["items"][0]["status"], "added");
        assert_eq!(job["items"][1]["problem"], "Private video.");
        let track = job["items"][0]["trackId"].as_str().expect("a track");
        let track = server
            .get(&format!("/api/v1/tracks/{track}"), &session)
            .await;
        assert_eq!(track.body["data"]["title"], "Found Song");

        let other = server.register("bob").await;
        let hidden = server.get(&format!("{uri}/{id}"), &other).await;
        assert_eq!(hidden.status, StatusCode::NOT_FOUND);
        let wrong = json!({"address": "file:///etc/passwd", "wholeList": false});
        let refused = server.call_json(Method::POST, uri, &session, &wrong).await;
        assert_eq!(refused.status, StatusCode::BAD_REQUEST);
    }
}
