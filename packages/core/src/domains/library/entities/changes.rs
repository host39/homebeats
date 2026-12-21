use std::fmt;
use std::str::FromStr;

use uuid::Uuid;

use crate::domains::library::entities::track::Track;
use crate::shared::errors::DomainError;

/// How far a client has followed the library. Clients treat its text as opaque.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ChangeCursor {
    /// The index the revision counts in. A rebuilt index has a new one.
    pub index_id: Uuid,
    pub revision: u64,
}

impl fmt::Display for ChangeCursor {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}", self.index_id.simple(), self.revision)
    }
}

impl FromStr for ChangeCursor {
    type Err = DomainError;

    fn from_str(text: &str) -> Result<Self, DomainError> {
        text.split_once('.')
            .and_then(|(index_id, revision)| {
                Some(Self {
                    index_id: index_id.parse().ok()?,
                    revision: revision.parse().ok()?,
                })
            })
            .ok_or_else(|| {
                DomainError::validation("This is not a cursor from this server.")
                    .with_field("since")
            })
    }
}

/// What happened to the library after a cursor.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LibraryChanges {
    /// New and changed tracks as they are now.
    pub tracks: Vec<Track>,
    /// Tracks that are gone or whose file is missing.
    pub removed: Vec<Uuid>,
    pub cursor: ChangeCursor,
    /// Whether changes after `cursor` are left.
    pub more: bool,
    /// These changes start with an empty library, so the client forgets what it knew.
    pub from_start: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursors_survive_the_trip_through_a_client() {
        let cursor = ChangeCursor {
            index_id: Uuid::now_v7(),
            revision: 42,
        };
        let read: ChangeCursor = cursor.to_string().parse().expect("a cursor");
        assert_eq!(read, cursor);
        for text in ["", "42", "x.42", "0.1.2"] {
            assert!(text.parse::<ChangeCursor>().is_err(), "{text}");
        }
    }
}
