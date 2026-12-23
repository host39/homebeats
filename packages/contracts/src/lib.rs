//! Transport contracts: request and response DTOs shared by the API and the web app.
//!
//! - The API serializes these types and documents them in OpenAPI (`utoipa::ToSchema`).
//! - `cargo test -p homebeats-contracts` exports TypeScript bindings to `ts/generated/`, which the
//!   Zod schemas in `ts/index.ts` must satisfy. Run `make contracts` after changing a type.
//!
//! JSON fields are camelCase on the wire. This crate must not depend on core, database, or
//! HTTP framework crates.

pub mod device;
pub mod edits;
pub mod envelopes;
pub mod error;
pub mod health;
pub mod history;
pub mod imports;
pub mod library;
pub mod players;
pub mod playlists;
pub mod shares;

pub use crate::device::{
    ChooseServerRequest, DeviceKeyResponse, DeviceResponse, Downloads, KeepDeviceKeyRequest,
    SaveFileQuery, SavedFileResponse, Selection, SyncResponse,
};
pub use crate::edits::{
    ArtworkQuery, EditTracksRequest, EditedTracksResponse, FailedEditResponse,
    LyricsSuggestionResponse, ReleaseSuggestionResponse, TagChangesRequest, TagSuggestionResponse,
};
pub use crate::envelopes::{DetailsResponse, ListResponse};
pub use crate::error::ErrorResponse;
pub use crate::health::{HealthResponse, ReadyResponse};
pub use crate::history::{
    ChapterResponse, ChapterVersionResponse, DeleteChapterQuery, SaveChapterRequest,
};
pub use crate::imports::{
    ImportItemResponse, ImportItemStatus, ImportResponse, ImportStatus, StartImportRequest,
};
pub use crate::library::{
    AlbumOrder, AlbumResponse, ArtistResponse, ChangesResponse, FolderResponse, GenreResponse,
    LibraryResponse, ListAlbumsQuery, ListArtistsQuery, ListChangesQuery, ListFoldersQuery,
    ListTracksQuery, LyricLineResponse, LyricsMatchResponse, LyricsResponse, MediaTicketResponse,
    SaveLyricsRequest, ScanResponse, SearchQuery, SearchResponse, TrackOrder, TrackResponse,
    UploadTrackQuery,
};
pub use crate::players::{NewPlayerPasswordResponse, PlayerPasswordResponse};
pub use crate::playlists::{
    AddPlaylistTracksRequest, CreatePlaylistRequest, ImportPlaylistQuery, ImportedPlaylistResponse,
    MovePlaylistEntryRequest, PlaylistEntryResponse, PlaylistResponse, RenamePlaylistRequest,
};
pub use crate::shares::{
    CreateShareRequest, ShareKind, ShareResponse, SharedMusicResponse, SharedTrackResponse,
};
