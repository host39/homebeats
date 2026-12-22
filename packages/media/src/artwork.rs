//! Covers: reading them from music files and folders, and making smaller copies.

use std::fs::{self, File};
use std::io::{self, Cursor, ErrorKind};
use std::path::{Path, PathBuf};

use homebeats_core::{Artwork, DomainError, DomainResult};
use image::codecs::jpeg::JpegEncoder;
use image::{ImageReader, Limits};
use lofty::ape::{APE_PICTURE_TYPES, ApeTag};
use lofty::file::TaggedFileExt;
use lofty::picture::{Picture, PictureType};
use lofty::tag::{ItemValue, Tag, TagType};
use tokio::sync::Semaphore;

use crate::{blocking, tags};

/// Names under which other programs keep an album's cover beside its tracks.
const NAMES: [&str; 6] = ["cover", "Cover", "folder", "Folder", "front", "Front"];
const EXTENSIONS: [&str; 3] = ["jpg", "jpeg", "png"];
const MAX_IMAGE_BYTES: u64 = 20 * 1024 * 1024;

const JPEG_QUALITY: u8 = 85;
/// Memory one image may take unpacked: about 6500 by 6500 pixels.
const MAX_PIXEL_BYTES: u64 = 128 * 1024 * 1024;
/// Images unpacked at once, which bounds the memory together with the limit above.
static RESIZES: Semaphore = Semaphore::const_new(2);

/// The front cover inside the file, or else its first picture.
fn embedded(path: &Path) -> DomainResult<Option<Artwork>> {
    let file = File::open(path).map_err(tags::read_failed)?;
    let tagged = tags::probe(path, &file, true)?;
    let pictures: Vec<Picture> = tagged.tags().iter().flat_map(pictures).collect();
    let front = pictures
        .iter()
        .find(|picture| picture.pic_type() == PictureType::CoverFront);
    // A picture in another format counts as none.
    let picture = front.or(pictures.first());
    Ok(picture.and_then(|picture| Artwork::new(picture.data().to_vec()).ok()))
}

/// The cover of one music file: the one inside, or with `look_beside` an image in its folder.
pub async fn read_artwork(file: PathBuf, look_beside: bool) -> DomainResult<Option<Artwork>> {
    blocking(move || {
        if let Some(artwork) = embedded(&file)? {
            return Ok(Some(artwork));
        }
        let folder = file.parent().filter(|_| look_beside);
        folder.map_or(Ok(None), |folder| {
            beside(folder)
                .map_err(|error| DomainError::internal("media.artwork.read.failed", error))
        })
    })
    .await
}

pub fn pictures(tag: &Tag) -> Vec<Picture> {
    if tag.tag_type() != TagType::Ape {
        return tag.pictures().to_vec();
    }
    // lofty keeps the pictures of an APE tag as plain binary items.
    let ape = ApeTag::from(tag.clone());
    APE_PICTURE_TYPES
        .iter()
        .filter_map(|key| match ape.get(key)?.value() {
            ItemValue::Binary(bytes) => Picture::from_ape_bytes(key, bytes).ok(),
            _ => None,
        })
        .collect()
}

/// The cover image lying in `folder`. Links are not followed.
fn beside(folder: &Path) -> io::Result<Option<Artwork>> {
    for name in NAMES {
        for extension in EXTENSIONS {
            let file = folder.join(format!("{name}.{extension}"));
            match fs::symlink_metadata(&file) {
                Ok(metadata) if metadata.is_file() && metadata.len() <= MAX_IMAGE_BYTES => {
                    if let Ok(artwork) = Artwork::new(fs::read(&file)?) {
                        return Ok(Some(artwork));
                    }
                }
                Err(error) if error.kind() != ErrorKind::NotFound => return Err(error),
                _ => {}
            }
        }
    }
    Ok(None)
}

/// Smallest and largest copy a client can ask for.
pub const THUMBNAIL_SIZES: std::ops::RangeInclusive<u32> = 32..=1200;

/// A copy that fits a square of `size` pixels, for lists. An image that is small enough
/// already, or that cannot be unpacked, stays as it is.
pub async fn thumbnail(artwork: Artwork, size: u32) -> DomainResult<Artwork> {
    let _slot = RESIZES
        .acquire()
        .await
        .map_err(|error| DomainError::internal("media.artwork.resize.failed", error))?;
    blocking(move || Ok(shrink(&artwork, size).unwrap_or(artwork))).await
}

fn shrink(artwork: &Artwork, size: u32) -> Option<Artwork> {
    let mut limits = Limits::default();
    limits.max_alloc = Some(MAX_PIXEL_BYTES);
    let mut reader = ImageReader::new(Cursor::new(artwork.bytes()))
        .with_guessed_format()
        .ok()?;
    reader.limits(limits);
    let image = reader.decode().ok()?;
    if image.width() <= size && image.height() <= size {
        return None;
    }
    let mut bytes = Vec::new();
    // JPEG has no transparency, so the copy drops the alpha channel.
    let small = image.thumbnail(size, size).into_rgb8();
    small
        .write_with_encoder(JpegEncoder::new_with_quality(&mut bytes, JPEG_QUALITY))
        .ok()?;
    Artwork::new(bytes).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::png;

    #[tokio::test]
    async fn shrinks_large_images_only() {
        let large = Artwork::new(png(300, 150)).expect("a PNG");
        let small = thumbnail(large.clone(), 100).await.expect("resized");
        let image = image::load_from_memory(small.bytes()).expect("an image");
        assert_eq!((image.width(), image.height()), (100, 50));
        let same = thumbnail(large.clone(), 300).await.expect("kept");
        assert_eq!(same, large);
    }

    #[tokio::test]
    async fn a_broken_image_stays_as_it_is() {
        let broken = Artwork::new(vec![0xff, 0xd8, 0xff, 0]).expect("starts like a JPEG");
        let same = thumbnail(broken.clone(), 100).await.expect("kept");
        assert_eq!(same, broken);
    }
}
