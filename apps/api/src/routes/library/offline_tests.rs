//! `homebeats-offline`, which the native apps use, against the real routes.

use std::fs;
use std::path::Path;

use axum::body::Body;
use axum::http::{Method, StatusCode};
use homebeats_contracts::{Downloads, Selection};
use homebeats_database::DbPool;
use homebeats_offline::{OfflineError, OfflineLibrary, OfflineSettings, ServerClient};
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

use crate::helpers::testing::TestServer;

/// A signed-in device with its own folders.
struct Device {
    server: TestServer,
    session: String,
    client: ServerClient,
    listening: JoinHandle<()>,
    state: TempDir,
    music: TempDir,
    library: OfflineLibrary,
    settings: OfflineSettings,
}

impl Device {
    async fn start(db: DbPool) -> Self {
        let server = TestServer::start(db).await;
        let session = server.register("alice").await;
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
        let address = format!("http://{}/", listener.local_addr().expect("bound"));
        let router = server.router.clone();
        let listening = tokio::spawn(async move {
            axum::serve(listener, router).await.expect("served");
        });
        // Another test may have installed it already.
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let client = ServerClient::new(reqwest::Client::new(), &address, session.clone());
        let (state, music) = (folder(), folder());
        Self {
            library: OfflineLibrary::open(state.path().to_owned(), "alice").expect("opened"),
            settings: OfflineSettings {
                downloads: Downloads::default(),
                folder: music.path().join("Homebeats"),
            },
            server,
            session,
            client,
            listening,
            state,
            music,
        }
    }

    async fn sync(&self) {
        let synced = self.library.sync(&self.client, &self.settings).await;
        synced.expect("synced");
        let status = self.library.status().borrow().clone();
        assert_eq!((status.failed, status.problem), (0, None));
        assert_eq!(status.ready, status.wanted);
    }

    async fn upload(&self, title: &str, album: &str) -> String {
        let created = self.server.upload(title, &self.session).await;
        let id = created.body["data"]["id"].as_str().expect("an id");
        self.edit(id, json!({"artist": "Band", "album": album}))
            .await;
        id.to_owned()
    }

    async fn edit(&self, id: &str, changes: Value) {
        let edit = json!({"trackIds": [id], "changes": changes});
        let uri = "/api/v1/tracks";
        let answer = self
            .server
            .call_json(Method::PATCH, uri, &self.session, &edit)
            .await;
        assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
    }

    async fn lyrics(&self, id: &str, text: &str) {
        let uri = format!("/api/v1/tracks/{id}/lyrics");
        let lyrics = json!({ "text": text });
        self.server
            .call_json(Method::PUT, &uri, &self.session, &lyrics)
            .await;
    }

    /// Every file in the folder, without unfinished work.
    fn files(&self) -> Vec<String> {
        let mut files = Vec::new();
        collect(&self.settings.folder, "", &mut files);
        files.sort();
        files
    }

    fn read(&self, path: &str) -> Vec<u8> {
        fs::read(self.settings.folder.join(path)).expect("read")
    }
}

impl Drop for Device {
    fn drop(&mut self) {
        self.listening.abort();
    }
}

fn folder() -> TempDir {
    tempfile::tempdir().expect("a temporary folder")
}

fn collect(folder: &Path, prefix: &str, files: &mut Vec<String>) {
    for entry in fs::read_dir(folder).expect("listed") {
        let entry = entry.expect("read");
        let name = entry.file_name().into_string().expect("a name");
        let path = format!("{prefix}{name}");
        if name.starts_with('.') {
            continue;
        }
        if entry.path().is_dir() {
            collect(&entry.path(), &format!("{path}/"), files);
        } else {
            files.push(path);
        }
    }
}

#[sqlx::test(migrations = false)]
#[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
async fn copies_follow_the_library(db: DbPool) {
    let device = Device::start(db).await;
    let one = device.upload("One", "First").await;
    let two = device.upload("Two", "First").await;
    device.lyrics(&one, "[00:01.00] La").await;
    device.sync().await;
    let paths = [
        "Band/First/One.lrc",
        "Band/First/One.wav",
        "Band/First/Two.wav",
    ];
    assert_eq!(device.files(), paths);
    let track = device.server.state.library.track(one.parse().expect("id"));
    let original = device
        .server
        .folder
        .path()
        .join(track.await.expect("track").path.as_str());
    assert_eq!(
        device.read(paths[1]),
        fs::read(original).expect("read"),
        "the server's own bytes"
    );

    device
        .edit(&one, json!({"title": "Uno", "album": "Second"}))
        .await;
    device.lyrics(&one, "[00:02.00] Le").await;
    let uri = format!("/api/v1/tracks/{two}");
    device
        .server
        .call(Method::DELETE, &uri, &device.session, Body::empty())
        .await;
    device.sync().await;
    assert_eq!(
        device.files(),
        ["Band/Second/Uno.lrc", "Band/Second/Uno.wav"]
    );
    assert!(
        device
            .read("Band/Second/Uno.lrc")
            .starts_with(b"[00:02.00]")
    );

    device.listening.abort();
    let failed = device.library.sync(&device.client, &device.settings).await;
    assert!(matches!(failed, Err(OfflineError::Unreachable(_))));
    let restarted = OfflineLibrary::open(device.state.path().to_owned(), "alice");
    let restarted = restarted.expect("opened");
    let file = restarted.file(&one).expect("plays without the server");
    assert!(file.ends_with("Band/Second/Uno.wav"));
    assert_eq!(restarted.tracks()[0].title, "Uno");
}

#[sqlx::test(migrations = false)]
#[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
async fn a_device_keeps_what_was_chosen(db: DbPool) {
    let mut device = Device::start(db).await;
    device.upload("One", "First").await;
    let two = device.upload("Two", "Second").await;
    let three = device.upload("Three", "Third").await;
    let create = json!({"name": "Mix", "trackIds": [three]});
    let uri = "/api/v1/playlists";
    let playlist = device
        .server
        .call_json(Method::POST, uri, &device.session, &create)
        .await;
    let playlist = playlist.body["data"]["id"].as_str().expect("an id");
    device.sync().await;
    assert_eq!(device.files().len(), 3, "everything by default");

    device.settings.downloads = Downloads::Selected(Selection {
        tracks: vec![two.clone()],
        playlists: vec![playlist.to_owned()],
        ..Selection::default()
    });
    device.sync().await;
    assert_eq!(
        device.files(),
        ["Band/Second/Two.wav", "Band/Third/Three.wav"]
    );
    let entries = format!("/api/v1/playlists/{playlist}");
    device
        .server
        .call(Method::DELETE, &entries, &device.session, Body::empty())
        .await;
    device.sync().await;
    assert_eq!(device.files(), ["Band/Second/Two.wav"]);

    device.settings.downloads = Downloads::Selected(Selection {
        artists: vec!["BAND".to_owned()],
        ..Selection::default()
    });
    device.sync().await;
    assert_eq!(device.files().len(), 3);

    device.settings.downloads = Downloads::Nothing;
    device.sync().await;
    assert!(device.files().is_empty(), "only streaming");
    assert_eq!(device.library.tracks().len(), 3, "still known");
    assert_eq!(device.library.file(&two), None);
}

#[sqlx::test(migrations = false)]
#[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
async fn other_files_in_the_folder_stay(db: DbPool) {
    let mut device = Device::start(db).await;
    let one = device.upload("One", "First").await;
    let place = device.settings.folder.join("Band/First");
    fs::create_dir_all(&place).expect("created");
    fs::write(place.join("One.wav"), "mine").expect("written");
    device.sync().await;
    assert_eq!(
        device.files(),
        ["Band/First/One (2).wav", "Band/First/One.wav"]
    );

    let moved = device.music.path().join("Elsewhere");
    device.settings.folder = moved;
    device.sync().await;
    assert_eq!(device.files(), ["Band/First/One (2).wav"], "moved");
    assert_eq!(fs::read(place.join("One.wav")).expect("read"), b"mine");
    assert!(!place.join("One (2).wav").exists());

    // Without its index the app finds its copies again.
    for downloads in [Downloads::Nothing, Downloads::Everything] {
        device.settings.downloads = downloads;
        device.sync().await;
    }
    let before = device.library.file(&one).expect("a copy");
    let before = fs::metadata(before).and_then(|data| data.created());
    let state = folder();
    device.library = OfflineLibrary::open(state.path().to_owned(), "alice").expect("a new index");
    device.sync().await;
    assert_eq!(device.files(), ["Band/First/One.wav"]);

    let copy = device.library.file(&one).expect("a copy");
    let after = fs::metadata(&copy).and_then(|data| data.created());
    assert_eq!(after.ok(), before.ok(), "not downloaded again");
    fs::write(copy, "changed here").expect("written");
    device.settings.downloads = Downloads::Nothing;
    device.sync().await;
    assert_eq!(device.read("Band/First/One.wav"), b"changed here");

    device.settings.downloads = Downloads::Everything;
    device.sync().await;
    fs::remove_dir_all(&device.settings.folder).expect("unplugged");
    let failed = device.library.sync(&device.client, &device.settings).await;
    assert!(matches!(failed, Err(OfflineError::FolderMissing)));

    device.client.set_token("expired".to_owned());
    let failed = device.library.sync(&device.client, &device.settings).await;
    assert!(matches!(failed, Err(OfflineError::SignedOut)));
}
