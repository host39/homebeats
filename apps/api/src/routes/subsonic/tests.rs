use axum::body::Body;
use axum::http::header::{CONTENT_RANGE, CONTENT_TYPE, RANGE};
use axum::http::{Method, Request, StatusCode};
use homebeats_database::DbPool;
use homebeats_media::testing::png;
use rsauth::Scope;
use serde_json::{Value, json};

use crate::helpers::auth::testing::{access_token, disable, read_token, reset_password};
use crate::helpers::testing::{TestResponse, TestServer, app, get, send};

/// A player of one account.
struct Player<'a> {
    server: &'a TestServer,
    sign_in: String,
}

impl Player<'_> {
    async fn fetch(&self, method: &str, query: &str) -> TestResponse {
        let uri = format!("/rest/{method}?{}&{query}", self.sign_in);
        get(self.server.router.clone(), &uri).await
    }

    /// The JSON answer, which has to be a success.
    async fn ask(&self, method: &str, query: &str) -> Value {
        let mut answer = self.fetch(method, &format!("f=json&{query}")).await;
        let answer = answer.body["subsonic-response"].take();
        assert_eq!(answer["status"], "ok", "{method} {query}: {answer}");
        answer
    }

    async fn failure(&self, method: &str, query: &str) -> u64 {
        let answer = self.fetch(method, &format!("f=json&{query}")).await;
        assert_eq!(answer.status, StatusCode::OK);
        let answer = &answer.body["subsonic-response"];
        assert_eq!(answer["status"], "failed", "{method} {query}: {answer}");
        answer["error"]["code"].as_u64().expect("a code")
    }
}

const PASSWORD: &str = "/api/v1/player-password";

async fn player<'a>(server: &'a TestServer, session: &str) -> Player<'a> {
    let created = server
        .call(Method::POST, PASSWORD, session, Body::empty())
        .await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);
    let data = &created.body["data"];
    let (username, password) = (data["username"].as_str(), data["password"].as_str());
    let sign_in = format!(
        "u={}&p={}&v=1.16.1&c=test",
        username.expect("a name"),
        password.expect("a password")
    );
    Player { server, sign_in }
}

#[sqlx::test(migrations = false)]
#[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
async fn an_access_token_cannot_make_a_player_password(db: DbPool) {
    let server = TestServer::start(db).await;
    let session = server.register("alice").await;
    let scopes = vec![Scope::Read, Scope::Write];
    let token = access_token(&server.identity, &session, scopes).await;
    let refused = server
        .call(Method::POST, PASSWORD, &token, Body::empty())
        .await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN);
    let none = server.get(PASSWORD, &session).await;
    assert_eq!(none.body["data"], Value::Null);
}

fn text(value: &Value) -> &str {
    value.as_str().expect("text")
}

#[tokio::test]
async fn tells_how_to_sign_in_without_a_sign_in() {
    let uri = "/rest/getOpenSubsonicExtensions.view?f=json";
    let answer = get(app().await, uri).await;
    let answer = &answer.body["subsonic-response"];
    assert_eq!(answer["openSubsonic"], true);
    assert_eq!(
        answer["openSubsonicExtensions"][0],
        json!({"name": "apiKeyAuthentication", "versions": [1]})
    );
    let answer = get(app().await, "/rest/ping.view").await;
    assert_eq!(answer.headers[CONTENT_TYPE], "application/xml");
    let body = String::from_utf8_lossy(&answer.bytes);
    assert!(body.contains("<error code=\"10\""), "{body}");
}

#[sqlx::test(migrations = false)]
#[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
async fn a_player_browses_and_plays_the_library(db: DbPool) {
    let server = TestServer::start(db).await;
    let session = server.register("alice").await;
    let track = server.upload("Déjà Vu", &session).await.body["data"].take();
    let edit = json!({
        "trackIds": [track["id"]],
        "changes": {"artist": "Band", "album": "First", "year": 1999, "genre": "Rock"}
    });
    let uri = "/api/v1/tracks";
    let edited = server.call_json(Method::PATCH, uri, &session, &edit).await;
    assert_eq!(edited.status, StatusCode::OK);
    let player = player(&server, &session).await;

    player.ask("ping", "").await;
    let artists = player.ask("getArtists.view", "").await;
    let index = &artists["artists"]["index"][0];
    assert_eq!(index["name"], "B");
    let artist = format!("id={}", text(&index["artist"][0]["id"]));
    let albums = player.ask("getArtist", &artist).await;
    let album = format!("id={}", text(&albums["artist"]["album"][0]["id"]));
    let songs = player.ask("getAlbum", &album).await;
    let song = &songs["album"]["song"][0];
    assert_eq!(song["title"], "Déjà Vu");
    assert_eq!(song["duration"], 1);
    assert_eq!(song["suffix"], "wav");
    let id = format!("id={}", text(&song["id"]));

    let folder = player.ask("getMusicDirectory", &album).await;
    assert_eq!(folder["directory"]["child"][0]["id"], song["id"]);
    let found = player.ask("search3", "query=deja").await;
    assert_eq!(found["searchResult3"]["song"][0]["id"], song["id"]);
    let everything = player.ask("search3", "query=%22%22&songCount=500").await;
    assert_eq!(everything["searchResult3"]["album"][0]["name"], "First");
    let list = |answer: &Value| answer["albumList2"]["album"].as_array().map(Vec::len);
    for (query, count) in [
        ("type=newest", 1),
        ("type=byYear&fromYear=2000&toYear=1990", 1),
        ("type=byYear&fromYear=2000&toYear=2010", 0),
        ("type=byGenre&genre=rock", 1),
        ("type=starred", 0),
    ] {
        let answer = player.ask("getAlbumList2", query).await;
        assert_eq!(list(&answer), Some(count), "{query}");
    }
    let genres = player.ask("getGenres", "").await;
    assert_eq!(genres["genres"]["genre"][0]["value"], "Rock");

    let request = Request::get(format!("/rest/stream?{}&{id}", player.sign_in))
        .header(RANGE, "bytes=0-3")
        .body(Body::empty())
        .expect("request");
    let part = send(server.router.clone(), request).await;
    assert_eq!(part.status, StatusCode::PARTIAL_CONTENT);
    assert_eq!(part.bytes.as_ref(), b"RIFF");
    assert!(part.headers.contains_key(CONTENT_RANGE));

    let request = Request::post("/rest/download.view")
        .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from(format!("{}&{id}", player.sign_in)))
        .expect("request");
    let whole = send(server.router.clone(), request).await;
    assert_eq!(whole.status, StatusCode::OK);
    assert!(whole.bytes.starts_with(b"RIFF"));

    let art = format!("id={}&size=64", text(&song["coverArt"]));
    assert_eq!(player.failure("getCoverArt", &art).await, 70);
    let uri = format!("/api/v1/tracks/{}/artwork", text(&track["id"]));
    server
        .call(Method::PUT, &uri, &session, png(200, 200))
        .await;
    let cover = player.fetch("getCoverArt", &art).await;
    assert_eq!(cover.headers[CONTENT_TYPE], "image/jpeg");

    let uri = format!("/api/v1/tracks/{}/lyrics", text(&track["id"]));
    let lyrics = json!({"text": "[00:01.50] La la"});
    server.call_json(Method::PUT, &uri, &session, &lyrics).await;
    let lyrics = player.ask("getLyricsBySongId", &id).await;
    let lines = &lyrics["lyricsList"]["structuredLyrics"][0]["line"];
    assert_eq!(*lines, json!([{"start": 1500, "value": "La la"}]));

    for empty in ["getStarred2", "getArtistInfo2", "getNowPlaying", "scrobble"] {
        player.ask(empty, &id).await;
    }
    assert_eq!(player.failure("getSong", "id=tr-1").await, 70);
    assert_eq!(player.failure("star", &id).await, 0);
}

#[sqlx::test(migrations = false)]
#[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
async fn playlists_are_the_same_in_players_and_apps(db: DbPool) {
    let server = TestServer::start(db).await;
    let session = server.register("alice").await;
    let other = server.register("bob").await;
    let mut songs = Vec::new();
    for title in ["One", "Two", "Three"] {
        let created = server.upload(title, &session).await;
        songs.push(format!("tr-{}", text(&created.body["data"]["id"])));
    }
    let alice = player(&server, &session).await;
    let form = format!(
        "{}&f=json&name=Mix&songId={}&songId={}",
        alice.sign_in, songs[0], songs[1]
    );
    let request = Request::post("/rest/createPlaylist.view")
        .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from(form))
        .expect("request");
    let created = send(server.router.clone(), request).await;
    let playlist = &created.body["subsonic-response"]["playlist"];
    assert_eq!(playlist["songCount"], 2, "{}", created.body);
    let id = text(&playlist["id"]);
    let titles = |answer: &Value| -> Vec<String> {
        let entries = answer["playlist"]["entry"].as_array().expect("entries");
        let title = |entry: &Value| text(&entry["title"]).to_owned();
        entries.iter().map(title).collect()
    };

    let change = format!(
        "playlistId={id}&name=Best&songIdToAdd={}&songIndexToRemove=0",
        songs[2]
    );
    alice.ask("updatePlaylist", &change).await;
    let read = alice.ask("getPlaylist", &format!("id={id}")).await;
    assert_eq!(titles(&read), ["Two", "Three"]);
    let shown = server.get("/api/v1/playlists", &session).await;
    assert_eq!(shown.body["items"][0]["name"], "Best");

    let replaced = format!("playlistId={id}&songId={}", songs[2]);
    let read = alice.ask("createPlaylist", &replaced).await;
    assert_eq!(titles(&read), ["Three"]);

    let bob = player(&server, &other).await;
    let query = format!("id={id}");
    assert_eq!(bob.failure("getPlaylist", &query).await, 70);
    assert_eq!(bob.failure("deletePlaylist", &query).await, 70);
    alice.ask("deletePlaylist", &query).await;
    let left = alice.ask("getPlaylists", "").await;
    assert_eq!(left["playlists"]["playlist"], json!([]));
}

#[sqlx::test(migrations = false)]
#[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
async fn only_valid_credentials_open_the_player_routes(db: DbPool) {
    let server = TestServer::start(db).await;
    let admin = server.register("alice").await;
    let session = server.register("bob").await;
    let none = server.get(PASSWORD, &session).await;
    assert_eq!(none.body, json!({"data": null}));
    let earlier = player(&server, &session).await;
    let current = player(&server, &session).await;
    assert_eq!(earlier.failure("ping", "").await, 40, "replaced");
    current.ask("ping", "").await;
    let shown = server.get(PASSWORD, &session).await;
    assert_eq!(shown.body["data"]["username"], "bob");
    assert_eq!(shown.body["data"]["password"], Value::Null);
    assert_eq!(current.failure("startScan", "").await, 50);
    assert_eq!(current.failure("getUser", "username=alice").await, 50);

    let token = read_token(&server.identity, &session).await;
    let by_key = Player {
        server: &server,
        sign_in: format!("apiKey={token}"),
    };
    let info = by_key.ask("tokenInfo", "").await;
    assert_eq!(info["tokenInfo"]["username"], "bob");
    let refused = by_key.failure("createPlaylist", "name=Mix").await;
    assert_eq!(refused, 44, "the key may only read");
    assert_eq!(by_key.failure("ping", "u=bob").await, 43);

    let session = reset_password(&server.identity, &admin, &session, "bob").await;
    assert_eq!(current.failure("ping", "").await, 40, "a reset account");
    let ended = server.get(PASSWORD, &session).await;
    assert_eq!(ended.body, json!({"data": null}));
    let current = player(&server, &session).await;
    current.ask("ping", "").await;

    disable(&server.identity, &admin, &session).await;
    assert_eq!(current.failure("ping", "").await, 40, "a disabled account");
    let admin_player = player(&server, &admin).await;
    server
        .call(Method::DELETE, PASSWORD, &admin, Body::empty())
        .await;
    assert_eq!(admin_player.failure("ping", "").await, 40, "deleted");
}
