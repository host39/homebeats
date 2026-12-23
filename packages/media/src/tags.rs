//! Reading audio files with lofty.

use std::fs::File;
use std::io::{self, BufReader, Seek};
use std::path::Path;

use homebeats_core::{
    AudioFile, AudioFormat, AudioProperties, DomainError, DomainResult, TrackTags,
};
use jiff::Timestamp;
use lofty::config::ParseOptions;
use lofty::file::{AudioFile as _, FileType, TaggedFile, TaggedFileExt};
use lofty::probe::Probe;
use lofty::tag::{Accessor, ItemKey, Tag};

use crate::fingerprint::fingerprint;

const UNREADABLE: &str = "This file is no music Homebeats can read.";

/// The time a scan compares, in the precision the database keeps.
pub fn modified_at(metadata: &std::fs::Metadata) -> io::Result<Timestamp> {
    let modified = Timestamp::try_from(metadata.modified()?).map_err(io::Error::other)?;
    Timestamp::from_microsecond(modified.as_microsecond()).map_err(io::Error::other)
}

pub fn read_failed(error: io::Error) -> DomainError {
    DomainError::internal("media.file.read.failed", error)
}

pub fn read(path: &Path) -> DomainResult<AudioFile> {
    let mut file = File::open(path).map_err(read_failed)?;
    let metadata = file.metadata().map_err(read_failed)?;
    let size = metadata.len();
    let fingerprint = fingerprint(&mut file, size).map_err(read_failed)?;
    file.rewind().map_err(read_failed)?;

    let tagged = probe(path, &file, false)?;
    let format = format(tagged.file_type()).ok_or_else(|| DomainError::validation(UNREADABLE))?;
    let properties = properties(&tagged, format)?;
    let tag = tagged.primary_tag().or_else(|| tagged.first_tag());

    Ok(AudioFile {
        tags: tag.map(track_tags).unwrap_or_default(),
        properties,
        fingerprint,
        size,
        modified_at: modified_at(&metadata).map_err(read_failed)?,
    })
}

/// The lyrics in the file's own tags.
pub fn lyrics(path: &Path) -> DomainResult<Option<String>> {
    let file = File::open(path).map_err(read_failed)?;
    let tagged = probe(path, &file, false)?;
    let lyrics = tagged.tags().iter().find_map(|tag| {
        tag.get_string(ItemKey::Lyrics)
            .or_else(|| tag.get_string(ItemKey::UnsyncLyrics))
    });
    Ok(lyrics.map(str::to_owned))
}

/// Parses the file. An edit reads the covers too, because saving writes back what was read.
pub fn probe(path: &Path, file: &File, covers: bool) -> DomainResult<TaggedFile> {
    let by_name = path
        .extension()
        .and_then(FileType::from_ext)
        .map(|kind| Probe::with_file_type(BufReader::new(file), kind));
    let probe = by_name.unwrap_or_else(|| Probe::new(BufReader::new(file)));
    probe
        .options(ParseOptions::new().read_cover_art(covers))
        .guess_file_type()
        .map_err(read_failed)?
        .read()
        .map_err(|error| {
            tracing::debug!(path = %path.display(), error = %error, "media.file.unreadable");
            DomainError::validation(UNREADABLE)
        })
}

fn format(kind: FileType) -> Option<AudioFormat> {
    match kind {
        FileType::Aac => Some(AudioFormat::Aac),
        FileType::Aiff => Some(AudioFormat::Aiff),
        FileType::Ape => Some(AudioFormat::Ape),
        FileType::Flac => Some(AudioFormat::Flac),
        FileType::Mpeg => Some(AudioFormat::Mp3),
        FileType::Mp4 => Some(AudioFormat::Mp4),
        FileType::Mpc => Some(AudioFormat::Musepack),
        FileType::Opus => Some(AudioFormat::Opus),
        FileType::Speex => Some(AudioFormat::Speex),
        FileType::Vorbis => Some(AudioFormat::Vorbis),
        FileType::Wav => Some(AudioFormat::Wav),
        FileType::WavPack => Some(AudioFormat::WavPack),
        _ => None,
    }
}

fn properties(tagged: &TaggedFile, format: AudioFormat) -> DomainResult<AudioProperties> {
    let properties = tagged.properties();
    let duration_ms = u64::try_from(properties.duration().as_millis()).unwrap_or_default();
    // Text or an image named `.mp3` can parse as a file without sound.
    if duration_ms == 0 {
        return Err(DomainError::validation(UNREADABLE));
    }
    Ok(AudioProperties {
        format,
        duration_ms,
        bitrate_kbps: properties.audio_bitrate().or(properties.overall_bitrate()),
        sample_rate: properties.sample_rate(),
        channels: properties.channels(),
        bit_depth: properties.bit_depth(),
    })
}

fn track_tags(tag: &Tag) -> TrackTags {
    let text = |key| {
        tag.get_string(key)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            // Postgres text cannot hold NUL, which some taggers leave behind.
            .map(|value| value.replace('\0', ""))
    };
    TrackTags {
        title: text(ItemKey::TrackTitle),
        artist: text(ItemKey::TrackArtist),
        album: text(ItemKey::AlbumTitle),
        album_artist: text(ItemKey::AlbumArtist),
        genre: text(ItemKey::Genre),
        year: tag.date().map(|date| date.year).filter(|year| *year > 0),
        track_number: tag.track().filter(|number| *number > 0),
        disc_number: tag.disk().filter(|number| *number > 0),
        compilation: text(ItemKey::FlagCompilation).is_some_and(|flag| flag == "1"),
    }
}
