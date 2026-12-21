use std::sync::RwLock;

use homebeats_contracts::{
    ChangesResponse, DetailsResponse, ListResponse, LyricsResponse, PlaylistEntryResponse,
    PlaylistResponse,
};
use reqwest::{Client, Response, StatusCode};
use serde::de::DeserializeOwned;

use crate::error::{OfflineError, OfflineResult};

/// The parts of the server's API that a sync needs.
pub struct ServerClient {
    http: Client,
    /// `https://music.example.com`, without a slash at the end.
    address: String,
    token: RwLock<String>,
}

impl ServerClient {
    /// `http` brings the app's TLS setup. `token` is a session or personal access token.
    pub fn new(http: Client, address: &str, token: String) -> Self {
        Self {
            http,
            address: address.trim_end_matches('/').to_owned(),
            token: RwLock::new(token),
        }
    }

    /// For apps whose sessions are renewed while a sync runs.
    pub fn set_token(&self, token: String) {
        *self.token.write().unwrap_or_else(|held| held.into_inner()) = token;
    }

    async fn get(&self, path: &str, query: &[(&str, &str)]) -> OfflineResult<Response> {
        let token = self
            .token
            .read()
            .unwrap_or_else(|held| held.into_inner())
            .clone();
        let request = self.http.get(format!("{}/api/v1{path}", self.address));
        let response = request.query(query).bearer_auth(token).send().await;
        let response = response.map_err(OfflineError::Unreachable)?;
        match response.status() {
            StatusCode::UNAUTHORIZED => Err(OfflineError::SignedOut),
            status if status.is_success() => Ok(response),
            status => Err(OfflineError::Refused(status.as_u16())),
        }
    }

    async fn json<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, &str)],
    ) -> OfflineResult<T> {
        let response = self.get(path, query).await?;
        response.json().await.map_err(OfflineError::Unreachable)
    }

    pub async fn changes(&self, since: Option<&str>) -> OfflineResult<ChangesResponse> {
        let query: Vec<_> = since.map(|since| ("since", since)).into_iter().collect();
        let answer: DetailsResponse<_> = self.json("/changes", &query).await?;
        Ok(answer.data)
    }

    pub async fn playlists(&self) -> OfflineResult<Vec<PlaylistResponse>> {
        let answer: ListResponse<_> = self.json("/playlists", &[]).await?;
        Ok(answer.items)
    }

    pub async fn entries(&self, playlist: &str) -> OfflineResult<Vec<PlaylistEntryResponse>> {
        let path = format!("/playlists/{playlist}/entries");
        let answer: ListResponse<_> = self.json(&path, &[]).await?;
        Ok(answer.items)
    }

    pub async fn lyrics(&self, track: &str) -> OfflineResult<Option<LyricsResponse>> {
        let path = format!("/tracks/{track}/lyrics");
        let answer: DetailsResponse<_> = self.json(&path, &[]).await?;
        Ok(answer.data)
    }

    pub async fn download(&self, track: &str) -> OfflineResult<Response> {
        self.get(&format!("/tracks/{track}/download"), &[]).await
    }
}
