use axum::body::Body;
use axum::http::header::CONTENT_DISPOSITION;
use axum::http::{Method, StatusCode};
use homebeats_database::DbPool;
use serde_json::{Value, json};

use crate::helpers::testing::{TestResponse, TestServer};

const PLAYLISTS: &str = "/api/v1/playlists";

async fn send(
    server: &TestServer,
    method: Method,
    uri: &str,
    token: &str,
    body: Value,
) -> TestResponse {
    server.call_json(method, uri, token, &body).await
}

/// Three uploaded tracks: One, Two, Three.
async fn tracks(server: &TestServer, token: &str) -> Vec<String> {
    let mut ids = Vec::new();
    for title in ["One", "Two", "Three"] {
        let created = server.upload(title, token).await;
        assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);
        ids.push(created.body["data"]["id"].as_str().expect("id").to_owned());
    }
    ids
}

/// The entry ids and the titles of a playlist.
async fn entries(server: &TestServer, uri: &str, token: &str) -> (Vec<String>, Vec<String>) {
    let list = server.get(&format!("{uri}/entries"), token).await;
    assert_eq!(list.status, StatusCode::OK, "{}", list.body);
    let text = |value: &Value| value.as_str().expect("text").to_owned();
    let items = list.body["items"].as_array().expect("items");
    items
        .iter()
        .map(|item| (text(&item["id"]), text(&item["track"]["title"])))
        .unzip()
}

#[sqlx::test(migrations = false)]
#[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
async fn edits_from_two_devices_both_count(db: DbPool) {
    let server = TestServer::start(db).await;
    let phone = server.register("alice").await;
    // A second token of the same account stands for another device.
    let laptop = server.sign_in_again(&phone).await;
    let ids = tracks(&server, &phone).await;
    let input = json!({"name": " Mix ", "trackIds": [ids[0], ids[1], ids[2], ids[0]]});
    let created = send(&server, Method::POST, PLAYLISTS, &phone, input).await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);
    assert_eq!(created.body["data"]["name"], "Mix");
    assert_eq!(created.body["data"]["trackCount"], 4);
    let uri = format!(
        "{PLAYLISTS}/{}",
        created.body["data"]["id"].as_str().expect("id")
    );

    let seen = server.get(PLAYLISTS, &laptop).await;
    assert_eq!(
        seen.body["items"][0], created.body["data"],
        "on both devices"
    );
    let (places, titles) = entries(&server, &uri, &laptop).await;
    assert_eq!(titles, ["One", "Two", "Three", "One"]);

    let first = format!("{uri}/entries/{}", places[0]);
    let removed = send(&server, Method::DELETE, &first, &phone, json!(null)).await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT);
    let third = format!("{uri}/entries/{}", places[2]);
    let input = json!({"beforeEntryId": places[1]});
    let moved = send(&server, Method::PATCH, &third, &phone, input).await;
    assert_eq!(moved.status, StatusCode::OK, "{}", moved.body);
    let (_, titles) = entries(&server, &uri, &phone).await;
    assert_eq!(titles, ["Three", "Two", "One"]);
    let input = json!({"beforeEntryId": null});
    send(&server, Method::PATCH, &third, &phone, input).await;
    let (_, titles) = entries(&server, &uri, &phone).await;
    assert_eq!(titles, ["Two", "One", "Three"]);

    let revision = server.get(&uri, &phone).await.body["data"]["revision"].clone();
    let input = json!({"beforeEntryId": places[0]});
    let gone = send(&server, Method::PATCH, &third, &phone, input).await;
    assert_eq!(gone.status, StatusCode::NOT_FOUND);
    let after = server.get(&uri, &phone).await.body["data"]["revision"].clone();
    assert_eq!(after, revision, "a failed edit changes nothing");

    let track = format!("/api/v1/tracks/{}", ids[1]);
    server
        .call(Method::DELETE, &track, &phone, Body::empty())
        .await;
    let after = server.get(&uri, &phone).await;
    assert_eq!(after.body["data"]["trackCount"], 2);
    assert_ne!(after.body["data"]["revision"], revision, "devices notice");
}

#[sqlx::test(migrations = false)]
#[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
async fn a_playlist_belongs_to_one_person(db: DbPool) {
    let server = TestServer::start(db).await;
    let owner = server.register("alice").await;
    let other = server.register("bob").await;
    let input = json!({"name": "Mine", "trackIds": []});
    let created = send(&server, Method::POST, PLAYLISTS, &owner, input).await;
    let uri = format!(
        "{PLAYLISTS}/{}",
        created.body["data"]["id"].as_str().expect("id")
    );
    assert_eq!(server.get(PLAYLISTS, &other).await.body["total"], 0);
    for (method, path, body) in [
        (Method::GET, String::new(), json!(null)),
        (Method::GET, "/entries".to_owned(), json!(null)),
        (Method::GET, "/m3u".to_owned(), json!(null)),
        (Method::PATCH, String::new(), json!({"name": "Theirs"})),
        (Method::POST, "/entries".to_owned(), json!({"trackIds": []})),
        (Method::DELETE, String::new(), json!(null)),
    ] {
        let refused = send(
            &server,
            method.clone(),
            &format!("{uri}{path}"),
            &other,
            body,
        )
        .await;
        assert_eq!(refused.status, StatusCode::NOT_FOUND, "{method} {path}");
    }
    assert_eq!(server.get(&uri, &owner).await.body["data"]["name"], "Mine");
}

#[sqlx::test(migrations = false)]
#[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
async fn a_playlist_travels_as_m3u(db: DbPool) {
    let server = TestServer::start(db).await;
    let token = server.register("alice").await;
    let ids = tracks(&server, &token).await;
    let input = json!({"name": "Road/Trip", "trackIds": [ids[1], ids[0]]});
    let created = send(&server, Method::POST, PLAYLISTS, &token, input).await;
    let id = created.body["data"]["id"].as_str().expect("id");
    let file = server.get(&format!("{PLAYLISTS}/{id}/m3u"), &token).await;
    assert_eq!(
        file.bytes,
        "#EXTM3U\n#PLAYLIST:Road/Trip\n\
         #EXTINF:1,Unknown Artist - Two\nUnknown Artist/Unknown Album/Two.wav\n\
         #EXTINF:1,Unknown Artist - One\nUnknown Artist/Unknown Album/One.wav\n"
    );
    assert_eq!(
        file.headers[CONTENT_DISPOSITION],
        "attachment; filename*=UTF-8''Road%2FTrip%2Em3u8"
    );

    let mut text = String::from_utf8(file.bytes.to_vec()).expect("text");
    text.push_str("/elsewhere/Missing.mp3\n");
    let import = format!("{PLAYLISTS}/import?name=Copy");
    let imported = server.call(Method::POST, &import, &token, text).await;
    assert_eq!(imported.status, StatusCode::CREATED, "{}", imported.body);
    let data = &imported.body["data"];
    assert_eq!(data["unmatched"], json!(["/elsewhere/Missing.mp3"]));
    let copy = format!(
        "{PLAYLISTS}/{}",
        data["playlist"]["id"].as_str().expect("id")
    );
    let (_, titles) = entries(&server, &copy, &token).await;
    assert_eq!(titles, ["Two", "One"]);
    let none = server.call(Method::POST, &import, &token, "x.mp3").await;
    assert_eq!(none.status, StatusCode::UNPROCESSABLE_ENTITY);
}
