use axum::extract::{RawQuery, State};
use axum::http::header::USER_AGENT;
use axum::http::{HeaderMap, StatusCode};
use axum::response::Redirect;
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

use super::*;

const ALBUM: &str = "c9fdb94c-4975-4ed6-a96f-ef6d80bb7738";
const SAMPLER: &str = "a9fdb94c-4975-4ed6-a96f-ef6d80bb7738";

/// What the databases were asked, with the caller's name.
type Asked = Arc<Mutex<Vec<String>>>;

async fn answer(asked: Asked, body: Value) -> (PublicCatalog, Asked) {
    let recorded = |State(asked): State<Asked>, RawQuery(query), headers: HeaderMap| async move {
        let agent = headers[USER_AGENT].to_str().expect("text").to_owned();
        let query: Option<String> = query;
        let mut asked = asked.lock().expect("not poisoned");
        asked.push(format!("{agent} {}", query.unwrap_or_default()));
        Json(body)
    };
    let app = Router::new()
        .route("/recording", get(recorded.clone()))
        .route("/release-group", get(recorded.clone()))
        .route("/search", get(recorded))
        .route(
            &format!("/release-group/{ALBUM}/front-1200"),
            get(|| async { Redirect::temporary("/image") }),
        )
        .route("/image", get(|| async { vec![0xff_u8, 0xd8, 0xff, 0xe0] }))
        .fallback(|| async { StatusCode::NOT_FOUND })
        .with_state(Arc::clone(&asked));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bound");
    let address = format!("http://{}", listener.local_addr().expect("address"));
    tokio::spawn(async move { axum::serve(listener, app).await });
    let catalog = PublicCatalog {
        client: Client::new(Some("https://music.example.com"), false).expect("client"),
        addresses: Addresses {
            music_brainz: address.clone(),
            cover_art: address.clone(),
            lrclib: address,
        },
        pace: Pace::default(),
    };
    (catalog, asked)
}

fn query() -> RecordingQuery {
    RecordingQuery {
        title: "Say \"Hi\"".to_owned(),
        artist: Some("Band".to_owned()),
        album: None,
        duration_ms: 200_000,
    }
}

fn release(group: &str, title: &str, kinds: &Value, date: &str) -> Value {
    json!({
        "id": group, "title": title, "status": "Official", "date": date,
        "release-group": {"id": group, "title": title, "primary-type": "Album", "secondary-types": kinds},
        "media": [{"position": 1, "format": "CD", "track": [{"number": "7", "title": "Say"}], "track-count": 12}]
    })
}

#[tokio::test]
async fn suggests_tags_from_the_original_album_first() {
    let body = json!({"count": 1, "recordings": [{
        "id": ALBUM, "score": 100, "title": "Say \"Hi\"", "length": 201_000,
        "artist-credit": [{"name": "Band", "joinphrase": " feat. "}, {"name": "Guest"}],
        "releases": [
            release(SAMPLER, "Best Of", &json!(["Compilation"]), "1990"),
            release(ALBUM, "First", &json!([]), "1999-05-01"),
            release(ALBUM, "First", &json!([]), "2005"),
        ],
        "tags": [{"count": 1, "name": "pop"}, {"count": 4, "name": "rock"}]
    }]});
    let (catalog, asked) = answer(Asked::default(), body.clone()).await;
    let found = catalog.recordings(&query()).await.expect("answered");
    let albums: Vec<_> = found
        .iter()
        .map(|found| found.tags.album.as_deref())
        .collect();
    assert_eq!(albums, [Some("First"), Some("Best Of")]);
    let first = &found[0];
    assert_eq!(first.tags.artist.as_deref(), Some("Band feat. Guest"));
    assert_eq!(first.tags.genre.as_deref(), Some("rock"));
    assert_eq!(
        (
            first.tags.year,
            first.tags.track_number,
            first.tags.disc_number
        ),
        (Some(1999), Some(7), Some(1))
    );
    assert_eq!(first.release_id.to_string(), ALBUM);
    let asked = asked.lock().expect("not poisoned")[0].clone();
    assert!(asked.starts_with("Homebeats/"), "{asked}");
    assert!(asked.contains("( https://music.example.com )"), "{asked}");
    assert!(
        asked.contains("%5C%22Hi%5C%22"),
        "quotes are escaped: {asked}"
    );

    let (catalog, _) = answer(Asked::default(), body).await;
    let named = RecordingQuery {
        album: Some("best of".to_owned()),
        ..query()
    };
    let found = catalog.recordings(&named).await.expect("answered");
    assert_eq!(found[0].tags.album.as_deref(), Some("Best Of"));
}

#[tokio::test]
async fn finds_releases_and_their_covers() {
    let body = json!({"release-groups": [{
        "id": ALBUM, "score": 100, "title": "First", "first-release-date": "1999",
        "primary-type": "Album", "artist-credit": [{"name": "Band"}]
    }]});
    let (catalog, _) = answer(Asked::default(), body).await;
    let found = catalog.releases("First", Some("Band")).await;
    let found = found.expect("answered");
    assert_eq!(
        (found[0].artist.as_str(), found[0].year),
        ("Band", Some(1999))
    );
    let cover = catalog.artwork(found[0].id).await.expect("answered");
    assert!(cover.is_some(), "through the redirect");
    let other = SAMPLER.parse().expect("an id");
    assert_eq!(catalog.artwork(other).await.expect("answered"), None);
}

#[tokio::test]
async fn suggests_timed_lyrics_of_the_same_length_first() {
    let record = |duration, plain: &str, synced: Value| {
        json!({
            "id": 1, "trackName": "Say", "artistName": "Band", "albumName": "First",
            "duration": duration, "instrumental": false, "plainLyrics": plain, "syncedLyrics": synced
        })
    };
    let body = json!([
        record(320.0, "live", json!("[00:01.00] live")),
        record(200.0, "plain", Value::Null),
        record(201.0, "timed", json!("[00:01.00] timed")),
        record(200.0, "", Value::Null),
    ]);
    let (catalog, _) = answer(Asked::default(), body).await;
    let found = catalog.lyrics(&query()).await.expect("answered");
    let lines: Vec<_> = found
        .iter()
        .map(|found| found.lyrics.lines()[0].text.as_str())
        .collect();
    assert_eq!(lines, ["timed", "plain", "live"]);
}

#[tokio::test]
async fn an_unusable_answer_is_reported_as_unavailable() {
    let (catalog, _) = answer(Asked::default(), json!("busy")).await;
    let error = catalog.lyrics(&query()).await.expect_err("no list");
    assert_eq!(error.code(), "LOOKUP_UNAVAILABLE");
}

#[tokio::test(start_paused = true)]
async fn asks_music_brainz_once_a_second() {
    let pace = Pace::default();
    let start = tokio::time::Instant::now();
    for _ in 0..3 {
        pace.wait().await;
    }
    assert_eq!(start.elapsed().as_secs(), 2);
}
