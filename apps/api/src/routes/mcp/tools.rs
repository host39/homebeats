use std::sync::Arc;

use axum::http::request::Parts;
use homebeats_core::{
    Actor, AlbumQuery, AlbumSort, DomainError, DomainResult, PaginationOptions, TagChanges,
    TrackQuery, TrackSort, search_terms,
};
use rmcp::handler::server::common::Extension;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, Implementation, ServerCapabilities, ServerConfig};
use rmcp::{ServerHandler, tool, tool_handler, tool_router};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::config::AppState;
use crate::helpers::auth::{Caller, MayWrite};
use crate::routes::library::{finish, limited, track_ids};
use crate::routes::mcp::answers::{self, answer};
use crate::routes::mcp::arguments::{
    ChangePlaylist, CreatePlaylist, EditTags, FindAlbums, FindOrder, FindTracks, PlaylistId,
    SaveLyrics, TrackId,
};

const DEFAULT_RESULTS: u32 = 50;
const MAX_RESULTS: u32 = 200;

const INSTRUCTIONS: &str = "The person's own music library. To make a playlist from a mood or an \
    idea, read library_overview for the genres, collect fitting tracks with several find_tracks \
    calls (by genre, years, artist, or words; order random gives variety), choose from the \
    results, and call create_playlist once with the ids in playing order. Only tracks from this \
    library can be added. Playlists appear on all of the person's devices.";

/// The tools of one request.
#[derive(Clone)]
pub struct MusicTools {
    state: AppState,
}

fn reader(parts: &Parts) -> DomainResult<Actor> {
    let caller = parts.extensions.get::<Caller>();
    caller
        .map(|Caller(actor)| *actor)
        .ok_or_else(|| DomainError::internal("api.mcp.guard.missing", "the route has no guard"))
}

fn writer(parts: &Parts) -> DomainResult<Actor> {
    match parts.extensions.get::<MayWrite>() {
        Some(MayWrite(true)) => reader(parts),
        _ => Err(DomainError::forbidden(
            "This access token may only read. Making changes needs a token that may write.",
        )),
    }
}

fn read_id(id: &str) -> DomainResult<Uuid> {
    Uuid::parse_str(id).map_err(|_| DomainError::validation(format!("`{id}` is no id.")))
}

fn page(limit: Option<u32>, offset: Option<u32>) -> DomainResult<PaginationOptions> {
    Ok(PaginationOptions {
        limit: limited(limit, DEFAULT_RESULTS, MAX_RESULTS)?,
        offset: offset.unwrap_or_default(),
    })
}

fn years(from: Option<u16>, to: Option<u16>) -> Option<(u16, u16)> {
    (from.is_some() || to.is_some()).then(|| (from.unwrap_or(1), to.unwrap_or(9999)))
}

#[tool_router]
impl MusicTools {
    pub fn new(state: AppState) -> Self {
        Self { state }
    }

    /// How much music there is, and every genre with its number of tracks.
    #[tool(annotations(read_only_hint = true))]
    async fn library_overview(&self) -> CallToolResult {
        let read = async {
            let library = &self.state.library;
            let (summary, genres) = tokio::try_join!(library.summary(), library.genres())?;
            let genres: Vec<Value> = genres.iter().map(answers::genre).collect();
            Ok(json!({
                "trackCount": summary.track_count,
                "albumCount": summary.album_count,
                "artistCount": summary.artist_count,
                "genres": genres,
            }))
        };
        answer(read.await)
    }

    /// Finds tracks by words, genre, album, and years. `total` counts all matches.
    #[tool(annotations(read_only_hint = true))]
    async fn find_tracks(&self, Parameters(input): Parameters<FindTracks>) -> CallToolResult {
        let find = async {
            let query = TrackQuery {
                terms: search_terms(input.query.as_deref().unwrap_or_default()),
                album_id: input.album_id.as_deref().map(read_id).transpose()?,
                genre: input.genre,
                years: years(input.year_from, input.year_to),
                sort: match input.order {
                    FindOrder::Album => TrackSort::Album,
                    FindOrder::Title => TrackSort::Title,
                    FindOrder::Added => TrackSort::Added,
                    FindOrder::Random => TrackSort::Random,
                },
                page: page(input.limit, input.offset)?,
                ..TrackQuery::default()
            };
            let tracks = self.state.library.tracks(&query).await?;
            Ok(answers::list(&tracks, answers::track))
        };
        answer(find.await)
    }

    /// Finds albums by words, genre, and years. Pass an album's id to find_tracks for its tracks.
    #[tool(annotations(read_only_hint = true))]
    async fn find_albums(&self, Parameters(input): Parameters<FindAlbums>) -> CallToolResult {
        let find = async {
            let query = AlbumQuery {
                terms: search_terms(input.query.as_deref().unwrap_or_default()),
                artist_id: None,
                genre: input.genre,
                years: years(input.year_from, input.year_to),
                sort: match input.order {
                    FindOrder::Album => AlbumSort::Artist,
                    FindOrder::Title => AlbumSort::Title,
                    FindOrder::Added => AlbumSort::Added,
                    FindOrder::Random => AlbumSort::Random,
                },
                page: page(input.limit, input.offset)?,
            };
            let albums = self.state.library.albums(&query).await?;
            Ok(answers::list(&albums, answers::album))
        };
        answer(find.await)
    }

    /// The person's playlists.
    #[tool(annotations(read_only_hint = true))]
    async fn list_playlists(&self, Extension(parts): Extension<Parts>) -> CallToolResult {
        let read = async {
            let owner = reader(&parts)?.user_id;
            let playlists = self.state.playlists.list(owner).await?;
            let playlists: Vec<Value> = playlists.iter().map(answers::playlist).collect();
            Ok(json!(playlists))
        };
        answer(read.await)
    }

    /// A playlist with its tracks in order.
    #[tool(annotations(read_only_hint = true))]
    async fn get_playlist(
        &self,
        Extension(parts): Extension<Parts>,
        Parameters(input): Parameters<PlaylistId>,
    ) -> CallToolResult {
        let read = async {
            let owner = reader(&parts)?.user_id;
            self.whole_playlist(owner, read_id(&input.playlist_id)?)
                .await
        };
        answer(read.await)
    }

    /// Makes a playlist from tracks of the library.
    #[tool(annotations(destructive_hint = false))]
    async fn create_playlist(
        &self,
        Extension(parts): Extension<Parts>,
        Parameters(input): Parameters<CreatePlaylist>,
    ) -> CallToolResult {
        let create = async {
            let owner = writer(&parts)?.user_id;
            let tracks = track_ids(&input.track_ids)?;
            let playlists = &self.state.playlists;
            let playlist = playlists.create(owner, &input.name, &tracks).await?;
            Ok(answers::playlist(&playlist))
        };
        answer(create.await)
    }

    /// Renames a playlist, removes entries, adds tracks, or replaces all tracks.
    #[tool(annotations(destructive_hint = true))]
    async fn change_playlist(
        &self,
        Extension(parts): Extension<Parts>,
        Parameters(input): Parameters<ChangePlaylist>,
    ) -> CallToolResult {
        let change = async {
            let owner = writer(&parts)?.user_id;
            let id = read_id(&input.playlist_id)?;
            let added = track_ids(&input.add_track_ids)?;
            let removed = input.remove_entry_ids.iter().map(|entry| read_id(entry));
            let removed = removed.collect::<DomainResult<Vec<_>>>()?;
            let replaced = input.replace_track_ids.as_deref().map(track_ids);
            let replaced = replaced.transpose()?;
            if replaced.is_some() && !(added.is_empty() && removed.is_empty()) {
                return Err(DomainError::validation(
                    "Replace all tracks, or add and remove some, but not both.",
                ));
            }

            let playlists = &self.state.playlists;
            if let Some(name) = &input.name {
                playlists.rename(owner, id, name).await?;
            }
            if let Some(tracks) = replaced {
                playlists.replace(owner, id, &tracks).await?;
            }
            if !added.is_empty() {
                playlists.append(owner, id, &added).await?;
            }
            for entry in removed {
                playlists.remove(owner, id, entry).await?;
            }
            self.whole_playlist(owner, id).await
        };
        answer(change.await)
    }

    /// Deletes a playlist for good. Its tracks stay in the library.
    #[tool(annotations(destructive_hint = true))]
    async fn delete_playlist(
        &self,
        Extension(parts): Extension<Parts>,
        Parameters(input): Parameters<PlaylistId>,
    ) -> CallToolResult {
        let delete = async {
            let owner = writer(&parts)?.user_id;
            let id = read_id(&input.playlist_id)?;
            self.state.playlists.delete(owner, id).await?;
            Ok(json!({"deleted": id}))
        };
        answer(delete.await)
    }

    /// A track's lyrics as LRC or plain text, `null` without any.
    #[tool(annotations(read_only_hint = true))]
    async fn get_lyrics(&self, Parameters(input): Parameters<TrackId>) -> CallToolResult {
        let read = async {
            let lyrics = self.state.lyrics.get(read_id(&input.track_id)?).await?;
            Ok(json!({"lyrics": lyrics.map(|lyrics| lyrics.text().to_owned())}))
        };
        answer(read.await)
    }

    /// Looks for a track's lyrics in LRCLIB. Nothing is saved: pass a fitting result to
    /// save_lyrics.
    #[tool(annotations(read_only_hint = true, open_world_hint = true))]
    async fn suggest_lyrics(&self, Parameters(input): Parameters<TrackId>) -> CallToolResult {
        let look_up = async {
            let id = read_id(&input.track_id)?;
            let suggestions = self.state.lookups.lyrics(id).await?;
            let suggestions = suggestions.iter().map(|found| {
                json!({
                    "title": found.title,
                    "artist": found.artist,
                    "album": found.album,
                    "text": found.lyrics.text(),
                })
            });
            Ok(suggestions.collect())
        };
        answer(look_up.await)
    }

    /// Saves a track's lyrics beside its file, instead of earlier ones.
    #[tool(annotations(destructive_hint = true, idempotent_hint = true))]
    async fn save_lyrics(
        &self,
        Extension(parts): Extension<Parts>,
        Parameters(input): Parameters<SaveLyrics>,
    ) -> CallToolResult {
        let save = async {
            let actor = writer(&parts)?;
            let id = read_id(&input.track_id)?;
            let lyrics = Arc::clone(&self.state.lyrics);
            let saved = finish(async move { lyrics.save(actor, id, &input.text).await }).await?;
            Ok(json!({"saved": id, "synced": saved.is_synced()}))
        };
        answer(save.await)
    }

    /// Looks for a track's correct tags in MusicBrainz. Nothing is changed: pass fitting values
    /// to edit_tags.
    #[tool(annotations(read_only_hint = true, open_world_hint = true))]
    async fn suggest_tags(&self, Parameters(input): Parameters<TrackId>) -> CallToolResult {
        let look_up = async {
            let id = read_id(&input.track_id)?;
            let suggestions = self.state.lookups.tags(id).await?;
            let suggestions = suggestions.iter().map(|found| {
                let tags = &found.tags;
                json!({
                    "title": tags.title,
                    "artist": tags.artist,
                    "album": tags.album,
                    "albumArtist": tags.album_artist,
                    "genre": tags.genre,
                    "year": tags.year,
                    "trackNumber": tags.track_number,
                    "discNumber": tags.disc_number,
                })
            });
            Ok(suggestions.collect())
        };
        answer(look_up.await)
    }

    /// Writes the same tags into the files of 1 to 100 tracks. People may edit what they
    /// uploaded, and managers may edit everything.
    #[tool(annotations(destructive_hint = true, idempotent_hint = true))]
    async fn edit_tags(
        &self,
        Extension(parts): Extension<Parts>,
        Parameters(input): Parameters<EditTags>,
    ) -> CallToolResult {
        let edit = async {
            let actor = writer(&parts)?;
            let ids = track_ids(&input.track_ids)?;
            // Blank text clears a tag in the service, so only the numbers need a translation.
            let changes = TagChanges {
                title: input.title.map(Some),
                artist: input.artist.map(Some),
                album: input.album.map(Some),
                album_artist: input.album_artist.map(Some),
                genre: input.genre.map(Some),
                year: input.year.map(|year| (year > 0).then_some(year)),
                track_number: input
                    .track_number
                    .map(|number| (number > 0).then_some(number)),
                disc_number: input
                    .disc_number
                    .map(|number| (number > 0).then_some(number)),
                compilation: None,
            };
            let edits = Arc::clone(&self.state.edits);
            let outcome = finish(async move { edits.edit_tags(actor, &ids, changes).await });
            let outcome = outcome.await?;
            let failed: Vec<Value> = outcome
                .failed
                .iter()
                .map(|failed| json!({"trackId": failed.track_id, "problem": failed.message}))
                .collect();
            let edited: Vec<Value> = outcome.tracks.iter().map(answers::track).collect();
            Ok(json!({"edited": edited, "failed": failed}))
        };
        answer(edit.await)
    }

    async fn whole_playlist(&self, owner: homebeats_core::UserId, id: Uuid) -> DomainResult<Value> {
        let playlist = self.state.playlists.get(owner, id).await?;
        let entries = self.state.playlists.entries(owner, id).await?;
        let mut answer = answers::playlist(&playlist);
        answer["entries"] = entries.iter().map(answers::entry).collect();
        Ok(answer)
    }
}

#[tool_handler]
impl ServerHandler for MusicTools {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("homebeats", env!("CARGO_PKG_VERSION")))
            .with_instructions(INSTRUCTIONS)
    }
}
