use axum::body::Body;
use axum::http::header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE, HOST};
use axum::http::{Request, StatusCode};
use homebeats_database::DbPool;
use serde_json::{Value, json};

use crate::helpers::auth::testing::read_token;
use crate::helpers::testing::{TestResponse, TestServer, send};

/// An assistant that signs in with `token`.
struct Assistant<'a> {
    server: &'a TestServer,
    token: &'a str,
}

impl Assistant<'_> {
    async fn send(&self, method: &str, params: Value) -> TestResponse {
        let message = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params});
        let request = Request::post("/mcp")
            .header(HOST, "music.example.com")
            .header(AUTHORIZATION, format!("Bearer {}", self.token))
            .header(ACCEPT, "application/json, text/event-stream")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(message.to_string()))
            .expect("request");
        send(self.server.router.clone(), request).await
    }

    /// The tool's answer, or the message it failed with.
    async fn call(&self, tool: &str, arguments: Value) -> Result<Value, String> {
        let params = json!({"name": tool, "arguments": arguments});
        let answer = self.send("tools/call", params).await;
        assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
        let result = &answer.body["result"];
        let text = result["content"][0]["text"].as_str();
        let text = text.unwrap_or_else(|| panic!("no text: {}", answer.body));
        if result["isError"] == true {
            return Err(text.to_owned());
        }
        Ok(serde_json::from_str(text).expect("JSON"))
    }
}

#[sqlx::test(migrations = false)]
#[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
async fn an_assistant_builds_a_playlist_from_the_library(db: DbPool) {
    let server = TestServer::start(db).await;
    let session = server.register("alice").await;
    let assistant = Assistant {
        server: &server,
        token: &session,
    };
    for (title, genre, year) in [
        ("Calm", "Ambient", 1978),
        ("Loud", "Metal", 1986),
        ("Drift", "Ambient", 2010),
    ] {
        let created = server.upload(title, &session).await;
        let edit = json!({"trackIds": [created.body["data"]["id"]], "genre": genre, "year": year});
        let edited = assistant.call("edit_tags", edit).await.expect("edited");
        assert_eq!(edited["edited"][0]["genre"], genre);
    }

    let tools = assistant.send("tools/list", json!({})).await;
    let tools = tools.body["result"]["tools"].as_array().map(Vec::len);
    assert_eq!(tools, Some(13));
    let overview = assistant.call("library_overview", json!({})).await;
    assert_eq!(
        overview.expect("read")["genres"][0],
        json!({"name": "Ambient", "trackCount": 2})
    );
    let find = json!({"genre": "ambient", "yearTo": 1999, "order": "random"});
    let found = assistant.call("find_tracks", find).await.expect("found");
    assert_eq!(found["total"], 1);
    assert_eq!(found["items"][0]["title"], "Calm");
    let all = assistant.call("find_tracks", json!({})).await;
    let all = all.expect("found")["items"].clone();
    let ids: Vec<&Value> = (0..3).map(|place| &all[place]["id"]).collect();

    let create = json!({"name": "Rainy evening", "trackIds": [ids[0], ids[1]]});
    let created = assistant.call("create_playlist", create).await;
    let playlist = created.expect("created")["id"].clone();
    let shown = server.get("/api/v1/playlists", &session).await;
    assert_eq!(shown.body["items"][0]["name"], "Rainy evening");
    let read = json!({"playlistId": playlist});
    let read = assistant.call("get_playlist", read).await.expect("read");
    let change = json!({
        "playlistId": playlist,
        "addTrackIds": [ids[2]],
        "removeEntryIds": [read["entries"][0]["entryId"]]
    });
    let changed = assistant.call("change_playlist", change).await;
    let changed = changed.expect("changed");
    assert_eq!(changed["entries"][0]["track"]["id"], *ids[1]);
    assert_eq!(changed["entries"][1]["track"]["id"], *ids[2]);

    let save = json!({"trackId": ids[0], "text": "[00:01.00] La"});
    let saved = assistant.call("save_lyrics", save).await.expect("saved");
    assert_eq!(saved["synced"], true);
    let suggested = assistant.call("suggest_tags", json!({"trackId": ids[0]}));
    assert!(suggested.await.is_ok());
    let wrong = json!({"name": "Mix", "trackIds": ["nonsense"]});
    let failed = assistant.call("create_playlist", wrong).await;
    assert!(failed.is_err(), "the assistant reads why");
}

#[sqlx::test(migrations = false)]
#[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
async fn a_token_opens_only_what_it_may(db: DbPool) {
    let server = TestServer::start(db).await;
    let alice = server.register("alice").await;
    let bob = server.register("bob").await;
    let stranger = Assistant {
        server: &server,
        token: "nonsense",
    };
    let refused = stranger.send("tools/list", json!({})).await;
    assert_eq!(refused.status, StatusCode::UNAUTHORIZED);

    let owner = Assistant {
        server: &server,
        token: &alice,
    };
    let create = json!({"name": "Mix", "trackIds": []});
    let created = owner.call("create_playlist", create.clone()).await;
    let playlist = json!({"playlistId": created.expect("created")["id"]});
    let token = read_token(&server.identity, &bob).await;
    let reader = Assistant {
        server: &server,
        token: &token,
    };
    assert!(reader.call("list_playlists", json!({})).await.is_ok());
    assert!(reader.call("get_playlist", playlist).await.is_err());
    let failed = reader.call("create_playlist", create).await;
    assert!(failed.expect_err("read only").contains("may only read"));
}
