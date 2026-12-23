use jiff::Timestamp;

use crate::domains::library::entities::track::TrackTags;

/// The audio containers the library accepts. Files keep their original format.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum AudioFormat {
    Aac,
    Aiff,
    Ape,
    Flac,
    Mp3,
    Mp4,
    Musepack,
    Opus,
    Speex,
    Vorbis,
    Wav,
    WavPack,
}

impl AudioFormat {
    /// Each format with its media type and file extensions; the first extension names new files.
    const FORMATS: [(Self, &str, &[&str]); 12] = [
        (Self::Aac, "audio/aac", &["aac"]),
        (Self::Aiff, "audio/aiff", &["aiff", "aif"]),
        (Self::Ape, "audio/x-ape", &["ape"]),
        (Self::Flac, "audio/flac", &["flac"]),
        (Self::Mp3, "audio/mpeg", &["mp3"]),
        (Self::Mp4, "audio/mp4", &["m4a", "m4b", "mp4"]),
        (Self::Musepack, "audio/x-musepack", &["mpc"]),
        (Self::Opus, "audio/ogg", &["opus"]),
        (Self::Speex, "audio/ogg", &["spx"]),
        (Self::Vorbis, "audio/ogg", &["ogg", "oga"]),
        (Self::Wav, "audio/wav", &["wav"]),
        (Self::WavPack, "audio/x-wavpack", &["wv"]),
    ];

    /// The format a file name's extension stands for, ignoring case.
    pub fn parse_extension(extension: &str) -> Option<Self> {
        Self::FORMATS
            .iter()
            .find(|(_, _, extensions)| {
                extensions
                    .iter()
                    .any(|known| known.eq_ignore_ascii_case(extension))
            })
            .map(|(format, _, _)| *format)
    }

    pub fn extension(self) -> &'static str {
        self.entry().2[0]
    }

    pub fn content_type(self) -> &'static str {
        self.entry().1
    }

    fn entry(self) -> &'static (Self, &'static str, &'static [&'static str]) {
        Self::FORMATS
            .iter()
            .find(|(format, _, _)| *format == self)
            .unwrap_or(&Self::FORMATS[0])
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AudioProperties {
    pub format: AudioFormat,
    pub duration_ms: u64,
    pub bitrate_kbps: Option<u32>,
    pub sample_rate: Option<u32>,
    pub channels: Option<u8>,
    pub bit_depth: Option<u8>,
}

/// What reading one audio file yields.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AudioFile {
    pub tags: TrackTags,
    pub properties: AudioProperties,
    /// Identifies the content across moves and repeated uploads. It covers the size and samples
    /// of the file, because reading whole libraries from network disks takes hours.
    pub fingerprint: String,
    pub size: u64,
    pub modified_at: Timestamp,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_format_round_trips_through_its_extension() {
        for (format, content_type, _) in AudioFormat::FORMATS {
            assert_eq!(
                AudioFormat::parse_extension(format.extension()),
                Some(format)
            );
            assert_eq!(format.content_type(), content_type);
        }
    }

    #[test]
    fn extensions_ignore_case_and_refuse_other_files() {
        assert_eq!(
            AudioFormat::parse_extension("FLAC"),
            Some(AudioFormat::Flac)
        );
        assert_eq!(AudioFormat::parse_extension("jpg"), None);
    }
}
