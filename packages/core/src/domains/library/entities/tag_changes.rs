use crate::domains::library::entities::track::TrackTags;
use crate::shared::errors::{DomainError, DomainResult};

const MAX_TEXT: usize = 500;
const MAX_NUMBER: u32 = 9999;

/// New tag values. `None` keeps what the file has and `Some(None)` clears it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TagChanges {
    pub title: Option<Option<String>>,
    pub artist: Option<Option<String>>,
    pub album: Option<Option<String>>,
    pub album_artist: Option<Option<String>>,
    pub genre: Option<Option<String>>,
    pub year: Option<Option<u16>>,
    pub track_number: Option<Option<u32>>,
    pub disc_number: Option<Option<u32>>,
    pub compilation: Option<bool>,
}

impl TagChanges {
    /// Trims the texts and refuses values no tag should hold. Blank text clears a tag.
    pub fn checked(self) -> DomainResult<Self> {
        if self == Self::default() {
            return Err(DomainError::validation("Change at least one tag."));
        }
        Ok(Self {
            title: text("title", self.title)?,
            artist: text("artist", self.artist)?,
            album: text("album", self.album)?,
            album_artist: text("albumArtist", self.album_artist)?,
            genre: text("genre", self.genre)?,
            year: number("year", self.year)?,
            track_number: number("trackNumber", self.track_number)?,
            disc_number: number("discNumber", self.disc_number)?,
            compilation: self.compilation,
        })
    }

    /// `tags` with the changes made.
    pub fn apply(&self, tags: TrackTags) -> TrackTags {
        TrackTags {
            title: self.title.clone().unwrap_or(tags.title),
            artist: self.artist.clone().unwrap_or(tags.artist),
            album: self.album.clone().unwrap_or(tags.album),
            album_artist: self.album_artist.clone().unwrap_or(tags.album_artist),
            genre: self.genre.clone().unwrap_or(tags.genre),
            year: self.year.unwrap_or(tags.year),
            track_number: self.track_number.unwrap_or(tags.track_number),
            disc_number: self.disc_number.unwrap_or(tags.disc_number),
            compilation: self.compilation.unwrap_or(tags.compilation),
        }
    }
}

fn text(field: &str, change: Option<Option<String>>) -> DomainResult<Option<Option<String>>> {
    let Some(Some(value)) = change else {
        return Ok(change);
    };
    let value = value.trim();
    if value.chars().count() > MAX_TEXT {
        let message = format!("Keep it under {MAX_TEXT} characters.");
        return Err(DomainError::validation(message).with_field(field));
    }
    if value.chars().any(char::is_control) {
        return Err(DomainError::validation("Tags are a single line of text.").with_field(field));
    }
    Ok(Some((!value.is_empty()).then(|| value.to_owned())))
}

fn number<T: Copy + Into<u32>>(
    field: &str,
    change: Option<Option<T>>,
) -> DomainResult<Option<Option<T>>> {
    if let Some(Some(value)) = change
        && !(1..=MAX_NUMBER).contains(&value.into())
    {
        let message = format!("Enter a number from 1 to {MAX_NUMBER}.");
        return Err(DomainError::validation(message).with_field(field));
    }
    Ok(change)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_text_and_clears_blank_tags() {
        let changes = TagChanges {
            title: Some(Some("  Song ".to_owned())),
            genre: Some(Some(" ".to_owned())),
            year: Some(None),
            ..TagChanges::default()
        };
        let tags = changes.checked().expect("valid").apply(TrackTags {
            artist: Some("Kept".to_owned()),
            genre: Some("Rock".to_owned()),
            year: Some(1999),
            ..TrackTags::default()
        });
        let expected = TrackTags {
            title: Some("Song".to_owned()),
            artist: Some("Kept".to_owned()),
            ..TrackTags::default()
        };
        assert_eq!(tags, expected);
    }

    #[test]
    fn refuses_nothing_and_nonsense() {
        let refused = [
            TagChanges::default(),
            TagChanges {
                title: Some(Some("two\nlines".to_owned())),
                ..TagChanges::default()
            },
            TagChanges {
                artist: Some(Some("x".repeat(MAX_TEXT + 1))),
                ..TagChanges::default()
            },
            TagChanges {
                year: Some(Some(0)),
                ..TagChanges::default()
            },
        ];
        for changes in refused {
            assert!(changes.checked().is_err());
        }
    }
}
