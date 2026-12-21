use axum::body::Body;
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_RANGE, CONTENT_TYPE, RANGE};
use axum::http::{Method, Request, StatusCode};
use homebeats_database::DbPool;
use homebeats_media::testing::wav;
use serde_json::{Value, json};

use crate::helpers::auth::testing::{disable, read_token};
use crate::helpers::testing::{TestServer, app, get, send};

fn id(body: &Value) -> &str {
    body["data"]["id"].as_str().expect("an id")
}

#[tokio::test]
async fn every_route_needs_a_session() {
    let app = app().await;
    for uri in [
        "/api/v1/library",
        "/api/v1/artists",
        "/api/v1/tracks",
        "/api/v1/tracks/0198f000-0000-7000-8000-000000000000/stream",
        "/api/v1/tracks/0198f000-0000-7000-8000-000000000000/stream?ticket=wrong",
    ] {
        let response = get(app.clone(), uri).await;
        assert_eq!(response.status, StatusCode::UNAUTHORIZED, "{uri}");
        assert_eq!(response.body["code"], "UNAUTHORIZED");
    }
    let upload = Request::post("/api/v1/tracks?fileName=song.wav")
        .body(Body::from(wav(None)))
        .expect("request");
    let response = send(app, upload).await;
    assert_eq!(response.status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrations = false)]
#[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
async fn an_upload_is_filed_found_and_streamed(db: DbPool) {
    let server = TestServer::start(db).await;
    let token = server.register("alice").await;

    let created = server.upload("Déjà Vu", &token).await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);
    let track = &created.body["data"];
    assert_eq!(track["title"], "Déjà Vu");
    assert_eq!(track["path"], "Unknown Artist/Unknown Album/Déjà Vu.wav");
    assert_eq!(track["changeable"], true);
    assert_eq!(track["durationMs"], 1000);
    assert!(
        server
            .folder
            .path()
            .join("Unknown Artist/Unknown Album/Déjà Vu.wav")
            .is_file()
    );

    let again = server.upload("Déjà Vu", &token).await;
    assert_eq!(
        again.status,
        StatusCode::OK,
        "the same file is not stored twice"
    );
    assert_eq!(id(&again.body), id(&created.body));

    let found = server.get("/api/v1/search?query=deja", &token).await;
    assert_eq!(found.body["data"]["tracks"][0]["title"], "Déjà Vu");
    for uri in [
        "albums",
        "artists",
        "tracks",
        "folders?parent=Unknown%20Artist",
    ] {
        let list = server.get(&format!("/api/v1/{uri}"), &token).await;
        assert_eq!(list.status, StatusCode::OK, "{uri}: {}", list.body);
        assert_eq!(list.body["total"], 1, "{uri}");
    }
    let library = server.get("/api/v1/library", &token).await;
    assert_eq!(library.body["data"]["trackCount"], 1);

    let whole = server
        .get(
            &format!("/api/v1/tracks/{}/stream", id(&created.body)),
            &token,
        )
        .await;
    assert_eq!(whole.status, StatusCode::OK);
    assert_eq!(whole.bytes, wav(Some("Déjà Vu")), "the bytes never change");
}

#[sqlx::test(migrations = false)]
#[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
async fn a_scan_follows_the_folder(db: DbPool) {
    let server = TestServer::start(db).await;
    let token = server.register("alice").await;
    let file = server.folder.path().join("New/song.wav");
    std::fs::create_dir(server.folder.path().join("New")).expect("folder");
    std::fs::write(&file, wav(Some("Dropped"))).expect("written");
    server.state.scans.scan().await.expect("scanned");
    let library = server.get("/api/v1/library", &token).await;
    assert_eq!(library.body["data"]["scan"]["added"], 1);
    let tracks = server.get("/api/v1/tracks", &token).await;
    assert_eq!(tracks.body["items"][0]["title"], "Dropped");

    std::fs::remove_file(file).expect("removed");
    let track = tracks.body["items"][0]["id"].as_str().expect("an id");
    let stream = server
        .get(&format!("/api/v1/tracks/{track}/stream"), &token)
        .await;
    assert_eq!(
        stream.status,
        StatusCode::NOT_FOUND,
        "gone before the next scan"
    );
}

#[sqlx::test(migrations = false)]
#[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
async fn a_ticket_opens_parts_of_a_file_for_players_without_headers(db: DbPool) {
    let server = TestServer::start(db).await;
    let administrator = server.register("alice").await;
    let listener = server.register("bob").await;
    let created = server.upload("Song", &administrator).await;
    let track = id(&created.body);

    let ticket = server
        .call(
            Method::POST,
            "/api/v1/media-tickets",
            &listener,
            Body::empty(),
        )
        .await;
    assert_eq!(ticket.status, StatusCode::CREATED);
    let ticket = ticket.body["data"]["ticket"].as_str().expect("a ticket");
    let part = |uri: String, range: &str| {
        let request = Request::get(uri)
            .header(RANGE, range)
            .body(Body::empty())
            .expect("request");
        send(server.router.clone(), request)
    };

    let stream = format!("/api/v1/tracks/{track}/stream?ticket={ticket}");
    let file = wav(Some("Song"));
    let response = part(stream.clone(), "bytes=10-19").await;
    assert_eq!(response.status, StatusCode::PARTIAL_CONTENT);
    assert_eq!(response.headers[CONTENT_TYPE], "audio/wav");
    assert_eq!(
        response.headers[CONTENT_RANGE],
        format!("bytes 10-19/{}", file.len())
    );
    assert_eq!(response.bytes, &file[10..20]);
    let response = part(stream.clone(), "bytes=9999999-").await;
    assert_eq!(response.status, StatusCode::RANGE_NOT_SATISFIABLE);

    let download = format!("/api/v1/tracks/{track}/download?ticket={ticket}");
    let response = part(download, "bytes=0-").await;
    assert_eq!(
        response.headers[CONTENT_DISPOSITION],
        "attachment; filename*=UTF-8''Song%2Ewav"
    );

    let elsewhere = get(
        server.router.clone(),
        &format!("/api/v1/tracks?ticket={ticket}"),
    )
    .await;
    assert_eq!(elsewhere.status, StatusCode::UNAUTHORIZED, "media only");

    disable(&server.identity, &administrator, &listener).await;
    let response = part(stream, "bytes=0-").await;
    assert_eq!(
        response.status,
        StatusCode::UNAUTHORIZED,
        "account disabled"
    );
}

#[sqlx::test(migrations = false)]
#[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
async fn people_change_only_their_own_uploads(db: DbPool) {
    let server = TestServer::start(db).await;
    let administrator = server.register("alice").await;
    let uploader = server.register("bob").await;
    let other = server.register("carol").await;
    let created = server.upload("Song", &uploader).await;
    let uri = format!("/api/v1/tracks/{}", id(&created.body));

    let seen = server.get(&uri, &other).await;
    assert_eq!(seen.body["data"]["changeable"], false);
    let refused = server
        .call(Method::DELETE, &uri, &other, Body::empty())
        .await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN);
    let scan = "/api/v1/library/scan";
    let refused = server.call(Method::POST, scan, &other, Body::empty()).await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN);
    let started = server
        .call(Method::POST, scan, &administrator, Body::empty())
        .await;
    assert_eq!(started.status, StatusCode::ACCEPTED);

    let deleted = server
        .call(Method::DELETE, &uri, &uploader, Body::empty())
        .await;
    assert_eq!(deleted.status, StatusCode::NO_CONTENT);
    assert_eq!(
        server.get(&uri, &uploader).await.status,
        StatusCode::NOT_FOUND
    );
}

#[sqlx::test(migrations = false)]
#[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
async fn a_read_token_reads_and_changes_nothing(db: DbPool) {
    let server = TestServer::start(db).await;
    let session = server.register("alice").await;
    let token = read_token(&server.identity, &session).await;
    let library = server.get("/api/v1/library", &token).await;
    assert_eq!(library.status, StatusCode::OK);
    let refused = server.upload("Song", &token).await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN);
}

#[sqlx::test(migrations = false)]
#[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
async fn refuses_bad_uploads_and_queries(db: DbPool) {
    let server = TestServer::start(db).await;
    let token = server.register("alice").await;
    let upload = |name: &str, body: Vec<u8>| {
        let uri = format!("/api/v1/tracks?fileName={name}");
        let (server, token) = (&server, &token);
        async move { server.call(Method::POST, &uri, token, body).await }
    };
    let text = upload("notes.txt", b"hello".to_vec()).await;
    assert_eq!(text.status, StatusCode::BAD_REQUEST);
    let broken = upload("song.mp3", b"hello".to_vec()).await;
    assert_eq!(broken.status, StatusCode::BAD_REQUEST);
    let large = upload("song.wav", vec![0; 65 * 1024]).await;
    assert_eq!(large.status, StatusCode::PAYLOAD_TOO_LARGE);
    let staged = std::fs::read_dir(server.folder.path().join(".homebeats/uploads"))
        .expect("staging folder")
        .count();
    assert_eq!(staged, 0, "refused files leave nothing behind");

    for uri in ["tracks?limit=501", "tracks?albumId=nope", "tracks/nope"] {
        let response = server.get(&format!("/api/v1/{uri}"), &token).await;
        assert_eq!(response.status, StatusCode::BAD_REQUEST, "{uri}");
        assert_eq!(response.body["code"], json!("VALIDATION_ERROR"), "{uri}");
    }
}

#[sqlx::test(migrations = false)]
#[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
async fn lyrics_are_kept_as_lrc_beside_the_track(db: DbPool) {
    let server = TestServer::start(db).await;
    server.register("alice").await;
    let uploader = server.register("bob").await;
    let other = server.register("carol").await;
    let created = server.upload("Song", &uploader).await;
    let uri = format!("/api/v1/tracks/{}/lyrics", id(&created.body));
    let none = server.get(&uri, &other).await;
    assert_eq!(
        (none.status, &none.body["data"]),
        (StatusCode::OK, &Value::Null)
    );

    let input = json!({"text": "[00:01.50]Hello"});
    let refused = server.call_json(Method::PUT, &uri, &other, &input).await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN);
    let saved = server.call_json(Method::PUT, &uri, &uploader, &input).await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.body);
    let read = server.get(&uri, &other).await;
    assert_eq!(
        read.body["data"],
        json!({
            "synced": true,
            "lines": [{"startMs": 1500, "text": "Hello"}],
            "text": "[00:01.50]Hello"
        })
    );
    let file = server
        .folder
        .path()
        .join("Unknown Artist/Unknown Album/Song.lrc");
    assert_eq!(
        std::fs::read_to_string(&file).expect("an LRC file"),
        "[00:01.50]Hello\n"
    );
    let deleted = server
        .call(Method::DELETE, &uri, &uploader, Body::empty())
        .await;
    assert_eq!(deleted.status, StatusCode::NO_CONTENT);
    assert!(!file.exists());
}
