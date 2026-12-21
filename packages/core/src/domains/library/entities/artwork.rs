use crate::shared::errors::{DomainError, DomainResult};

/// Largest cover an edit takes: it is stored in every file of an album.
pub const MAX_ARTWORK_BYTES: usize = 5 * 1024 * 1024;

/// The image formats that every tag format and player supports.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ImageFormat {
    Jpeg,
    Png,
}

impl ImageFormat {
    pub fn content_type(self) -> &'static str {
        match self {
            Self::Jpeg => "image/jpeg",
            Self::Png => "image/png",
        }
    }
}

/// A cover image.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Artwork {
    format: ImageFormat,
    bytes: Vec<u8>,
}

impl Artwork {
    /// Accepts JPEG and PNG, told by the content whatever the sender calls it.
    pub fn new(bytes: Vec<u8>) -> DomainResult<Self> {
        let format = if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
            ImageFormat::Jpeg
        } else if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
            ImageFormat::Png
        } else {
            return Err(DomainError::validation(
                "Artwork must be a JPEG or PNG image.",
            ));
        };
        Ok(Self { format, bytes })
    }

    pub fn format(&self) -> ImageFormat {
        self.format
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_the_format_by_the_content() {
        let jpeg = Artwork::new(vec![0xff, 0xd8, 0xff, 0xe0]).expect("a JPEG");
        assert_eq!(jpeg.format().content_type(), "image/jpeg");
        let png = Artwork::new(b"\x89PNG\r\n\x1a\n...".to_vec()).expect("a PNG");
        assert_eq!(png.format(), ImageFormat::Png);
        assert!(Artwork::new(b"<svg/>".to_vec()).is_err());
    }
}
