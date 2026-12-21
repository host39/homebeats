use std::fmt;

use crate::domains::library::entities::audio::AudioFormat;
use crate::domains::library::entities::track::TrackTags;
use crate::shared::errors::{DomainError, DomainResult};

/// Longest generated folder or file name in bytes, below the 255 most file systems allow so a
/// number and an extension still fit.
const MAX_NAME_BYTES: usize = 180;

/// Names Windows reserves, with any extension.
const RESERVED_NAMES: [&str; 6] = ["con", "prn", "aux", "nul", "com", "lpt"];

/// A file's place below the music folder, with `/` between folders. It never leaves the folder:
/// no empty, `.`, `..`, or absolute parts.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TrackPath(String);

impl TrackPath {
    pub fn new(path: impl Into<String>) -> DomainResult<Self> {
        let path = path.into();
        let safe = path
            .split('/')
            .all(|part| !matches!(part, "" | "." | "..") && !part.contains(['\\', '\0']));
        if !safe {
            return Err(
                DomainError::validation("This is not a path in the library.").with_field("path"),
            );
        }
        Ok(Self(path))
    }

    /// `Album Artist/Album/1-02 Title.flac`: the place of a new file, safe on every system the
    /// apps run on.
    pub fn standard(tags: &TrackTags, title: &str, format: AudioFormat) -> Self {
        let mut name = String::new();
        if let Some(track) = tags.track_number {
            if let Some(disc) = tags.disc_number {
                name.push_str(&format!("{disc}-"));
            }
            name.push_str(&format!("{track:02} "));
        }
        name.push_str(title);
        Self(format!(
            "{}/{}/{}.{}",
            safe_name(tags.album_artist_name()),
            safe_name(tags.album_title()),
            safe_name(&name),
            format.extension()
        ))
    }

    /// The same place with ` (number)` before the extension, for a taken name.
    #[must_use]
    pub fn numbered(&self, number: u32) -> Self {
        match self.0.rsplit_once('.') {
            Some((stem, extension)) => Self(format!("{stem} ({number}).{extension}")),
            None => Self(format!("{} ({number})", self.0)),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn file_name(&self) -> &str {
        self.0.rsplit('/').next().unwrap_or_default()
    }

    /// The file name without its extension.
    pub fn stem(&self) -> &str {
        let name = self.file_name();
        name.rsplit_once('.').map_or(name, |(stem, _)| stem)
    }
}

impl fmt::Display for TrackPath {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

fn safe_name(name: &str) -> String {
    let replaced: String = name
        .chars()
        .map(|letter| match letter {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            control if control.is_control() => '_',
            other => other,
        })
        .collect();
    let mut end = replaced.len().min(MAX_NAME_BYTES);
    while !replaced.is_char_boundary(end) {
        end -= 1;
    }
    // A leading dot hides a file; Windows drops trailing dots and spaces.
    let trimmed = replaced[..end].trim().trim_matches('.').trim();
    let base = trimmed.split('.').next().unwrap_or_default().to_lowercase();
    let device = base.trim_end_matches(|letter: char| letter.is_ascii_digit());
    if trimmed.is_empty() || RESERVED_NAMES.contains(&device) {
        return format!("_{trimmed}");
    }
    trimmed.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn standard(tags: &TrackTags, title: &str) -> String {
        TrackPath::standard(tags, title, AudioFormat::Flac)
            .as_str()
            .to_owned()
    }

    #[test]
    fn refuses_paths_that_leave_the_folder() {
        for path in [
            "",
            "/etc/passwd",
            "../a.mp3",
            "a/../../b.mp3",
            "a//b.mp3",
            "a\\..\\b",
        ] {
            assert!(TrackPath::new(path).is_err(), "{path}");
        }
        assert!(TrackPath::new("Artist/Album/01 Song.mp3").is_ok());
    }

    #[test]
    fn files_tracks_by_album_artist_and_album() {
        let tags = TrackTags {
            artist: Some("AC/DC".to_owned()),
            album: Some("Live?".to_owned()),
            track_number: Some(2),
            disc_number: Some(1),
            ..TrackTags::default()
        };
        assert_eq!(standard(&tags, "T.N.T."), "AC_DC/Live_/1-02 T.N.T.flac");
    }

    #[test]
    fn generated_names_stay_inside_the_folder() {
        let tags = TrackTags {
            artist: Some("..".to_owned()),
            album: Some("nul".to_owned()),
            ..TrackTags::default()
        };
        let path = standard(&tags, &"é".repeat(300));
        assert!(path.starts_with("_/_nul/"), "{path}");
        assert!(path.len() < 220);
        assert!(TrackPath::new(path).is_ok());
    }

    #[test]
    fn numbers_a_taken_name() {
        let path = TrackPath::new("a/b.c/d.mp3").expect("valid");
        assert_eq!(path.numbered(2).as_str(), "a/b.c/d (2).mp3");
        assert_eq!(path.stem(), "d");
    }
}
