//! Audio files for tests.

/// One second of silence as a WAV file with an optional title tag.
pub fn wav(title: Option<&str>) -> Vec<u8> {
    let mut chunks = Vec::new();
    chunks.extend_from_slice(b"fmt \x10\0\0\0\x01\0\x01\0");
    chunks.extend_from_slice(&8000_u32.to_le_bytes());
    chunks.extend_from_slice(&8000_u32.to_le_bytes());
    chunks.extend_from_slice(b"\x01\0\x08\0data");
    chunks.extend_from_slice(&8000_u32.to_le_bytes());
    chunks.extend(std::iter::repeat_n(0x80, 8000));
    if let Some(title) = title {
        let mut text = title.as_bytes().to_vec();
        text.push(0);
        text.resize(text.len().next_multiple_of(2), 0);
        let length = u32::try_from(text.len()).expect("short title");
        chunks.extend_from_slice(b"LIST");
        chunks.extend_from_slice(&(length + 12).to_le_bytes());
        chunks.extend_from_slice(b"INFOINAM");
        chunks.extend_from_slice(&length.to_le_bytes());
        chunks.extend_from_slice(&text);
    }
    let mut file = b"RIFF".to_vec();
    let length = u32::try_from(chunks.len() + 4).expect("short file");
    file.extend_from_slice(&length.to_le_bytes());
    file.extend_from_slice(b"WAVE");
    file.extend(chunks);
    file
}

/// A dark PNG image.
pub fn png(width: u32, height: u32) -> Vec<u8> {
    let mut file = std::io::Cursor::new(Vec::new());
    image::RgbImage::new(width, height)
        .write_to(&mut file, image::ImageFormat::Png)
        .expect("written to memory");
    file.into_inner()
}
