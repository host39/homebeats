//! Registry of application tables and what the `readonly` role may read from them.
//!
//! Register each table as domains are added so readonly grants stay in sync. `migrate` revokes
//! `SELECT` on every table, then grants it back only for tables listed here.

/// A column the readonly role must not read, with the reason (for example a secret or token).
#[derive(Clone, Copy, Debug)]
pub struct OmittedColumn {
    pub name: &'static str,
    pub reason: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct TableDoc {
    pub name: &'static str,
    pub summary: &'static str,
    pub omitted_columns: &'static [OmittedColumn],
}

pub const SCHEMA_TABLES: &[TableDoc] = &[
    TableDoc {
        name: "library_state",
        summary: "The counter that orders library changes",
        omitted_columns: &[],
    },
    TableDoc {
        name: "artists",
        summary: "Artists named by the tags of the tracks",
        omitted_columns: &[],
    },
    TableDoc {
        name: "albums",
        summary: "Albums, each filed under its album artist",
        omitted_columns: &[],
    },
    TableDoc {
        name: "tracks",
        summary: "Music files and their tags",
        omitted_columns: &[],
    },
    TableDoc {
        name: "removed_tracks",
        summary: "Deleted tracks, for clients that keep copies",
        omitted_columns: &[],
    },
    TableDoc {
        name: "playlists",
        summary: "Playlists, each with one owner",
        omitted_columns: &[],
    },
    TableDoc {
        name: "playlist_entries",
        summary: "The tracks of the playlists in order",
        omitted_columns: &[],
    },
    TableDoc {
        name: "player_passwords",
        summary: "Sealed passwords for players that speak the Subsonic protocol",
        omitted_columns: &[OmittedColumn {
            name: "sealed",
            reason: "a password only the server can open",
        }],
    },
    TableDoc {
        name: "shares",
        summary: "Links that open one track, album, or playlist without an account",
        omitted_columns: &[],
    },
    TableDoc {
        name: "history_chapters",
        summary: "Play histories, encrypted on the listener's devices",
        omitted_columns: &[OmittedColumn {
            name: "sealed",
            reason: "plays only the listener's devices can open",
        }],
    },
];
