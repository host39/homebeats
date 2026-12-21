use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};

use sha2::{Digest, Sha256};

const SAMPLE_BYTES: u64 = 64 * 1024;

/// Hashes the size with the start, middle, and end of the file. A tag edit or another recording
/// changes it; reading three samples keeps the first scan of a large library short.
pub fn fingerprint(file: &mut File, size: u64) -> io::Result<String> {
    let mut hasher = Sha256::new();
    hasher.update(size.to_le_bytes());
    let mut sample = Vec::new();
    for start in [0, size / 2, size.saturating_sub(SAMPLE_BYTES)] {
        file.seek(SeekFrom::Start(start))?;
        sample.clear();
        file.take(SAMPLE_BYTES).read_to_end(&mut sample)?;
        hasher.update(&sample);
    }
    Ok(hasher
        .finalize()
        .iter()
        .take(16)
        .map(|byte| format!("{byte:02x}"))
        .collect())
}
