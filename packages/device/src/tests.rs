//! The whole device against a small server of its own.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::{Next, from_fn_with_state};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use homebeats_contracts::{
    ChangesResponse, DetailsResponse, ListResponse, PlaylistEntryResponse, PlaylistResponse,
};
use homebeats_media::testing::wav;
use reqwest::Method;
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::net::TcpListener;

use crate::testing::{MemoryKeys, track};
use crate::{DeviceOptions, Running, start};

const ORIGIN: &str = "tauri://localhost";

/// Answers with one track and one playlist, or as a proxy does while the server is down.
struct Server {
    address: String,
    down: Arc<AtomicBool>,
}

async fn gate(State(down): State<Arc<AtomicBool>>, request: Request, next: Next) -> Response {
    if down.load(Ordering::Relaxed) {
        return StatusCode::BAD_GATEWAY.into_response();
    }
    let open = request.uri().path() == "/health";
    let signed_in = request
        .headers()
        .get("authorization")
        .is_some_and(|value| value == "Bearer good");
    if open || signed_in {
        next.run(request).await
    } else {
        StatusCode::UNAUTHORIZED.into_response()
    }
}

fn details(data: Value) -> Json<Value> {
    Json(json!({ "data": data }))
}

async fn serve() -> Server {
    let file = wav(Some("Song"));
    let mut song = track("1", "Song", "Band", "First");
    song.size = file.len() as u64;
    let changes = ChangesResponse {
        tracks: vec![song.clone()],
        removed: Vec::new(),
        cursor: "1".to_owned(),
        more: false,
        from_start: false,
    };
    let playlist = PlaylistResponse {
        id: "mix".to_owned(),
        name: "Mix".to_owned(),
        revision: 1,
        track_count: 1,
        duration_ms: 1000,
        created_at: String::new(),
        updated_at: String::new(),
    };
    let entry = PlaylistEntryResponse {
        id: "entry".to_owned(),
        track: song,
    };
    let list = |items| ListResponse { items, total: 1 };
    let entries = ListResponse {
        items: vec![entry],
        total: 1,
    };
    let playlists = list(vec![playlist]);
    let lyrics = json!({"synced": true, "lines": [], "text": "[00:01.00] La"});
    let me = json!({"id": "alice"});
    let down = Arc::new(AtomicBool::new(false));
    let router = Router::new()
        .route(
            "/health",
            get(|| async { Json(json!({"status": "healthy"})) }),
        )
        .route("/api/auth/me", get(|| async { details(me) }))
        .route(
            "/api/auth/logout",
            post(|| async { StatusCode::NO_CONTENT }),
        )
        .route(
            "/api/v1/changes",
            get(|| async { Json(DetailsResponse { data: changes }) }),
        )
        .route("/api/v1/playlists", get(|| async { Json(playlists) }))
        .route(
            "/api/v1/playlists/mix/entries",
            get(|| async { Json(entries) }),
        )
        .route("/api/v1/tracks/1/lyrics", get(|| async { details(lyrics) }))
        .route("/api/v1/tracks/1/download", get(|| async { file }))
        .route(
            "/api/v1/tracks/{id}/stream",
            get(|request: Request| async move { request.uri().to_string() }),
        )
        .route("/api/v1/tracks", patch(|body: String| async { body }))
        .layer(from_fn_with_state(down.clone(), gate));
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
    let address = listener.local_addr().expect("bound").to_string();
    tokio::spawn(async move { axum::serve(listener, router).await });
    Server { address, down }
}

struct Page {
    device: Running,
    base: String,
    http: reqwest::Client,
}

impl Page {
    async fn open(home: &Path) -> Self {
        Self::open_with(home, Arc::default()).await
    }

    async fn open_with(home: &Path, keys: Arc<MemoryKeys>) -> Self {
        let options = DeviceOptions {
            state: home.join("state"),
            folder: home.join("Music"),
            downloads: home.join("Downloads"),
            shown_from: Some(home.to_owned()),
            keys,
            origins: vec![ORIGIN.to_owned()],
            choose_folder: None,
        };
        let device = start(options).await.expect("started");
        Self {
            base: device.address.clone(),
            device,
            http: reqwest::Client::new(),
        }
    }

    async fn call(&self, method: Method, path: &str, body: Option<Value>) -> reqwest::Response {
        let request = self.http.request(method, format!("{}{path}", self.base));
        let request = request.bearer_auth("good").header("origin", ORIGIN);
        let request = match body {
            Some(body) => request.json(&body),
            None => request,
        };
        request.send().await.expect("an answer")
    }

    async fn get(&self, path: &str) -> Value {
        let answer = self.call(Method::GET, path, None).await;
        assert_eq!(answer.status(), StatusCode::OK, "{path}");
        answer.json().await.expect("JSON")
    }

    async fn connect(&self, server: &Server) {
        let choice = json!({"address": server.address});
        let answer = self.call(Method::PUT, "/device/server", Some(choice)).await;
        assert_eq!(answer.status(), StatusCode::OK);
        self.get("/api/auth/me").await;
    }

    async fn synced(&self) {
        for _ in 0..200 {
            let device = self.get("/device").await;
            let sync = &device["data"]["sync"];
            if sync["ready"] == 1 && sync["running"] == false {
                return;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        panic!("the music did not arrive");
    }
}

async fn arrived(file: &Path) {
    for _ in 0..200 {
        if file.is_file() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("{} did not arrive", file.display());
}

fn home() -> TempDir {
    // The client of the tests takes the process default.
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    tempfile::tempdir().expect("a folder")
}

#[tokio::test]
async fn music_plays_on_without_the_server() {
    let (home, server) = (home(), serve().await);
    let page = Page::open(home.path()).await;
    page.connect(&server).await;
    page.synced().await;
    for path in ["/device/library/tracks?format=wav", "/device/tracks"] {
        assert_eq!(page.get(path).await["total"], 1, "{path}, also when online");
    }
    let copy = home.path().join("Music/Band/First/Song.wav");
    std::fs::remove_file(&copy).expect("deleted");
    let page = Page::open(home.path()).await;
    page.get("/api/auth/me").await;
    arrived(&copy).await;

    server.down.store(true, Ordering::Relaxed);
    let page = Page::open(home.path()).await;
    let me = page.get("/api/auth/me").await;
    assert_eq!(me["data"]["id"], "alice");
    assert_eq!(page.get("/device").await["data"]["online"], false);
    for (path, name) in [
        ("/api/v1/tracks?limit=5", "title"),
        ("/api/v1/albums", "title"),
        ("/api/v1/artists", "name"),
        ("/api/v1/folders", "name"),
        ("/api/v1/playlists", "name"),
        ("/api/v1/playlists/mix/entries", "id"),
    ] {
        let list = page.get(path).await;
        assert_eq!(list["total"], 1, "{path}");
        assert!(list["items"][0][name].is_string(), "{path}");
    }
    let lyrics = page.get("/api/v1/tracks/1/lyrics").await;
    assert_eq!(lyrics["data"]["lines"][0]["startMs"], 1000);
    let found = page.get("/api/v1/search?query=band").await;
    assert_eq!(found["data"]["albums"][0]["trackCount"], 1);
    let found = page.get("/api/v1/search?query=LA").await;
    assert_eq!(found["data"]["lyrics"][0]["line"], "La");

    let path = "/api/v1/tracks/1/stream?ticket=device";
    let request = page.http.get(format!("{}{path}", page.base));
    let part = request.header("range", "bytes=0-3").send().await;
    let part = part.expect("an answer");
    assert_eq!(part.status(), StatusCode::PARTIAL_CONTENT);
    assert_eq!(part.headers()["content-type"], "audio/wav");
    assert_eq!(part.text().await.expect("read"), "RIFF");

    let saved = page.call(Method::POST, "/device/tracks/1/file", None).await;
    let saved: Value = saved.json().await.expect("JSON");
    let copy = home.path().join("Downloads/Song.wav");
    assert_eq!(saved["data"]["path"], "Downloads/Song.wav");
    assert!(copy.is_file());

    let edit = page
        .call(Method::PATCH, "/api/v1/tracks", Some(json!({})))
        .await;
    assert_eq!(edit.status(), StatusCode::SERVICE_UNAVAILABLE);
    let error: Value = edit.json().await.expect("JSON");
    assert_eq!(error["code"], "OFFLINE");

    server.down.store(false, Ordering::Relaxed);
    let edit = page
        .call(Method::PATCH, "/api/v1/tracks", Some(json!({"a": 1})))
        .await;
    assert_eq!(edit.text().await.expect("read"), r#"{"a":1}"#);
    assert_eq!(page.get("/device").await["data"]["online"], true);
}

#[tokio::test]
async fn requests_reach_the_server_with_the_session() {
    let (home, server) = (home(), serve().await);
    let page = Page::open(home.path()).await;
    page.connect(&server).await;
    let path = "/api/v1/tracks/2/stream?ticket=device&x=1";
    let answer = page.http.get(format!("{}{path}", page.base)).send().await;
    let seen = answer.expect("an answer").text().await.expect("read");
    assert_eq!(seen, "/api/v1/tracks/2/stream?x=1", "without the ticket");

    page.synced().await;
    page.call(Method::POST, "/api/auth/logout", None).await;
    server.down.store(true, Ordering::Relaxed);
    let me = page.call(Method::GET, "/api/auth/me", None).await;
    assert_eq!(me.status(), StatusCode::SERVICE_UNAVAILABLE, "forgotten");
    assert!(home.path().join("Music/Band/First/Song.wav").is_file());
}

#[tokio::test]
async fn settings_last() {
    let (home, server) = (home(), serve().await);
    let page = Page::open(home.path()).await;
    page.connect(&server).await;
    page.synced().await;
    let nothing = Some(json!({"kind": "nothing"}));
    page.call(Method::PUT, "/device/downloads", nothing).await;
    for _ in 0..200 {
        if !home.path().join("Music/Band").exists() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert!(!home.path().join("Music/Band").exists());
    let device = Page::open(home.path()).await.get("/device").await;
    assert_eq!(device["data"]["downloads"]["kind"], "nothing");
    assert_eq!(
        device["data"]["server"],
        format!("http://{}", server.address)
    );

    let answer = page.call(Method::DELETE, "/device/server", None).await;
    let device: Value = answer.json().await.expect("JSON");
    assert_eq!(device["data"]["server"], Value::Null);
    let nobody = Some(json!({"address": "127.0.0.1:1"}));
    let answer = page.call(Method::PUT, "/device/server", nobody).await;
    assert_eq!(answer.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn the_key_stays_until_the_person_leaves() {
    let (home, server) = (home(), serve().await);
    let keys = Arc::<MemoryKeys>::default();
    let page = Page::open_with(home.path(), keys.clone()).await;
    let keep = async |page: &Page| {
        let body = Some(json!({"key": "a key"}));
        let answer = page.call(Method::PUT, "/device/key", body).await;
        assert_eq!(answer.status(), StatusCode::NO_CONTENT);
    };
    let kept = async |page: &Page| page.get("/device/key").await["data"]["key"].clone();
    keep(&page).await;
    assert_eq!(kept(&page).await, Value::Null, "nobody is signed in");

    page.connect(&server).await;
    keep(&page).await;
    let page = Page::open_with(home.path(), keys).await;
    assert_eq!(kept(&page).await, "a key", "after another start");

    let ways = [
        (Method::DELETE, "/device/key"),
        (Method::POST, "/api/auth/logout"),
        (Method::DELETE, "/device/server"),
    ];
    for (method, path) in ways {
        page.call(method, path, None).await;
        page.connect(&server).await;
        assert_eq!(kept(&page).await, Value::Null, "{path}");
        keep(&page).await;
    }
    let other = serve().await;
    page.connect(&other).await;
    page.connect(&server).await;
    assert_eq!(kept(&page).await, Value::Null, "another server");
}

#[tokio::test]
async fn only_the_page_gets_in() {
    let home = home();
    let page = Page::open(home.path()).await;
    let root = page.base.rsplit_once('/').expect("a secret").0;
    let guess = page.http.get(format!("{root}/device")).send().await;
    assert_eq!(guess.expect("an answer").status(), StatusCode::NOT_FOUND);
    for (origin, allowed) in [(ORIGIN, true), ("https://example.com", false)] {
        let request = page.http.get(format!("{}/device", page.base));
        let answer = request.header("origin", origin).send().await;
        let headers = answer.expect("an answer").headers().clone();
        assert_eq!(headers.contains_key("access-control-allow-origin"), allowed);
    }
}

#[tokio::test]
async fn an_open_port_stays_open() {
    let home = home();
    let page = Page::open(home.path()).await;
    page.get("/device").await;
    for _ in 0..3 {
        page.device.listen_again();
        // A new connection, as the page makes after a pause.
        let request = reqwest::Client::new().get(format!("{}/device", page.base));
        let answer = request.header("origin", ORIGIN).send().await;
        assert_eq!(answer.expect("an answer").status(), StatusCode::OK);
    }
}

#[tokio::test]
async fn music_is_found_where_the_system_moved_it() {
    let (home, server) = (home(), serve().await);
    let before = home.path().join("before");
    let page = Page::open(&before).await;
    page.connect(&server).await;
    page.synced().await;
    drop(page);

    let after = home.path().join("after");
    std::fs::rename(&before, &after).expect("moved");
    server.down.store(true, Ordering::Relaxed);
    let page = Page::open(&after).await;
    page.get("/api/auth/me").await;
    assert_eq!(page.get("/device").await["data"]["folder"], "Music");
    let address = format!("{}/api/v1/tracks/1/stream?ticket=device", page.base);
    let song = page.http.get(address).send().await.expect("an answer");
    assert_eq!(song.status(), StatusCode::OK);
}
