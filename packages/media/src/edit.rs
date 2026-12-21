//! Changing the tags and covers inside music files.

use std::fs::{self, File, OpenOptions};
use std::io::Seek;
use std::path::Path;

use homebeats_core::{Artwork, AudioFile, DomainError, DomainResult, ImageFormat, TagChanges};
use lofty::ape::{APE_PICTURE_TYPES, ApeTag};
use lofty::config::WriteOptions;
use lofty::file::{AudioFile as _, FileType, TaggedFileExt};
use lofty::picture::{MimeType, Picture, PictureType};
use lofty::tag::{Accessor, ItemKey, Tag, TagExt, TagType, items::Timestamp};

use crate::tags;
use crate::upload::write_failed;

/// How far the length may differ after an edit. Some formats only estimate it from the size.
const LENGTH_TOLERANCE_MS: u64 = 1000;

/// Edits a copy and swaps it in, so a crash or a full disk never leaves a damaged file, and
/// players that have the old one open keep reading it.
pub fn rewrite(file: &Path, staged: &Path, edit: impl Fn(&mut Tag)) -> DomainResult<AudioFile> {
    let result = edit_copy(file, staged, edit).and_then(|()| {
        let (before, after) = (tags::read(file)?, tags::read(staged)?);
        let (before, after) = (before.properties, after.properties);
        if before.format != after.format
            || before.duration_ms.abs_diff(after.duration_ms) > LENGTH_TOLERANCE_MS
        {
            return Err(refused());
        }
        fs::rename(staged, file).map_err(write_failed)
    });
    if result.is_err() {
        // The copy may not exist, and clearing leftovers at startup covers the rest.
        let _ = fs::remove_file(staged);
    }
    result?;
    tags::read(file)
}

fn edit_copy(file: &Path, staged: &Path, edit: impl Fn(&mut Tag)) -> DomainResult<()> {
    let source = File::open(file).map_err(tags::read_failed)?;
    let mut tagged = tags::probe(file, &source, true)?;
    let main = tagged.primary_tag_type();
    if tagged.tag(main).is_none() {
        let mut tag = tagged.first_tag().cloned().unwrap_or(Tag::new(main));
        tag.re_map(main);
        tagged.insert_tag(tag);
    }
    // A file may carry several kinds of tags, and players differ in which one they show.
    let kinds: Vec<_> = tagged.tags().iter().map(Tag::tag_type).collect();
    for kind in kinds {
        if let Some(tag) = tagged.tag_mut(kind) {
            edit(tag);
        }
    }

    fs::copy(file, staged).map_err(write_failed)?;
    let mut copy = OpenOptions::new()
        .read(true)
        .write(true)
        .open(staged)
        .map_err(write_failed)?;
    tagged
        .save_to(&mut copy, WriteOptions::default())
        .map_err(|error| {
            tracing::warn!(path = %file.display(), error = %error, "media.file.edit.refused");
            refused()
        })?;
    if let Some(tag) = tagged.tag(TagType::Ape)
        && FileType::tag_support(&tagged.file_type(), TagType::Ape).is_writable()
    {
        // lofty leaves the pictures out when it saves a generic APE tag.
        copy.rewind().map_err(write_failed)?;
        ApeTag::from(tag.clone())
            .save_to(&mut copy, WriteOptions::default())
            .map_err(|error| {
                tracing::warn!(path = %file.display(), error = %error, "media.file.edit.refused");
                refused()
            })?;
    }
    copy.sync_all().map_err(write_failed)
}

fn refused() -> DomainError {
    DomainError::validation("This file's tags cannot be changed.")
}

pub fn change_tags(tag: &mut Tag, changes: &TagChanges) {
    let mut text = |key, change: &Option<Option<String>>| {
        if let Some(value) = change {
            tag.remove_key(key);
            if let Some(value) = value {
                tag.insert_text(key, value.clone());
            }
        }
    };
    text(ItemKey::TrackTitle, &changes.title);
    text(ItemKey::TrackArtist, &changes.artist);
    text(ItemKey::AlbumTitle, &changes.album);
    text(ItemKey::AlbumArtist, &changes.album_artist);
    text(ItemKey::Genre, &changes.genre);
    if let Some(compilation) = changes.compilation {
        let flag = compilation.then(|| "1".to_owned());
        text(ItemKey::FlagCompilation, &Some(flag));
    }
    match changes.year {
        // The same year keeps a full date such as 1999-05-01.
        Some(Some(year)) if tag.date().is_none_or(|date| date.year != year) => {
            tag.set_date(Timestamp {
                year,
                ..Timestamp::default()
            });
        }
        Some(None) => tag.remove_date(),
        _ => {}
    }
    match changes.track_number {
        Some(Some(number)) => tag.set_track(number),
        Some(None) => tag.remove_track(),
        None => {}
    }
    match changes.disc_number {
        Some(Some(number)) => tag.set_disk(number),
        Some(None) => tag.remove_disk(),
        None => {}
    }
}

/// Replaces every picture: players that show the first one would keep showing an old cover.
pub fn change_cover(tag: &mut Tag, artwork: Option<&Artwork>) {
    if tag.tag_type() == TagType::Ape {
        let mut ape = ApeTag::from(tag.clone());
        for key in APE_PICTURE_TYPES {
            ape.remove(key);
        }
        *tag = ape.into();
    }
    while !tag.pictures().is_empty() {
        tag.remove_picture(0);
    }
    if let Some(artwork) = artwork {
        let kind = match artwork.format() {
            ImageFormat::Jpeg => MimeType::Jpeg,
            ImageFormat::Png => MimeType::Png,
        };
        tag.push_picture(
            Picture::unchecked(artwork.bytes().to_vec())
                .pic_type(PictureType::CoverFront)
                .mime_type(kind)
                .build(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::artwork::pictures;
    use crate::testing::png;

    #[test]
    fn replaces_the_cover_of_an_ape_tag() {
        let mut tag = Tag::new(TagType::Ape);
        for size in [10, 20] {
            let cover = Artwork::new(png(size, size)).expect("a PNG");
            change_cover(&mut tag, Some(&cover));
            // As it comes back from a file.
            tag = ApeTag::from(tag).into();
            let found = pictures(&tag);
            assert_eq!(found.len(), 1);
            assert_eq!(found[0].data(), cover.bytes());
        }
        change_cover(&mut tag, None);
        assert!(pictures(&tag).is_empty());
    }

    #[test]
    fn the_same_year_keeps_the_full_date() {
        let mut tag = Tag::new(TagType::Id3v2);
        tag.insert_text(ItemKey::RecordingDate, "1999-05-01".to_owned());
        let year = |year| TagChanges {
            year: Some(Some(year)),
            ..TagChanges::default()
        };
        change_tags(&mut tag, &year(1999));
        assert_eq!(tag.get_string(ItemKey::RecordingDate), Some("1999-05-01"));
        change_tags(&mut tag, &year(2001));
        assert_eq!(tag.get_string(ItemKey::RecordingDate), Some("2001"));
    }
}
