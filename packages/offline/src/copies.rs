//! The files on the device. Only files this app downloaded and nobody changed since are ever
//! replaced or deleted.

use std::fs::{self, File, FileTimes};
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use homebeats_contracts::TrackResponse;
use homebeats_core::{AudioFormat, TrackPath, TrackTags};
use jiff::Timestamp;

use crate::index::Copy;

/// Holds unfinished downloads. The leading dot hides it.
const WORK_FOLDER: &str = ".homebeats";
/// FAT, common on memory cards, keeps times in steps of two seconds.
const TIME_STEP_MS: i64 = 2000;

/// The usual place of the track: `Album Artist/Album/1-02 Title.flac`.
pub fn standard_path(track: &TrackResponse) -> Option<TrackPath> {
    let extension = track.path.rsplit_once('.')?.1;
    let tags = TrackTags {
        album: Some(track.album.clone()),
        album_artist: Some(track.album_artist.clone()),
        track_number: track.track_number,
        disc_number: track.disc_number,
        ..TrackTags::default()
    };
    let format = AudioFormat::parse_extension(extension)?;
    Some(TrackPath::standard(&tags, &track.title, format))
}

pub fn locate(folder: &Path, path: &str) -> PathBuf {
    path.split('/')
        .fold(folder.to_owned(), |path, part| path.join(part))
}

pub fn work_file(folder: &Path, track: &str) -> io::Result<PathBuf> {
    let work = folder.join(WORK_FOLDER);
    fs::create_dir_all(&work)?;
    Ok(work.join(format!("{track}.part")))
}

/// Size and time, or `None` when there is no file.
fn state(file: &Path) -> io::Result<Option<(u64, i64)>> {
    match fs::metadata(file) {
        Ok(data) => {
            let time = Timestamp::try_from(data.modified()?).map_err(io::Error::other)?;
            Ok(Some((data.len(), time.as_millisecond())))
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// Whether the copy is still the file that was downloaded.
pub fn untouched(folder: &Path, copy: &Copy) -> io::Result<bool> {
    Ok(state(&locate(folder, &copy.path))? == Some((copy.size, copy.saved_ms)))
}

fn server_time(track: &TrackResponse) -> Option<Timestamp> {
    track.modified_at.parse().ok()
}

fn describe(track: &TrackResponse, standard: &TrackPath, path: &TrackPath, saved_ms: i64) -> Copy {
    Copy {
        path: path.to_string(),
        standard_path: standard.to_string(),
        size: track.size,
        modified_at: track.modified_at.clone(),
        saved_ms,
        has_lyrics: false,
        lyrics_stale: true,
    }
}

/// The file at `path` when it is this version of the track, as after a lost index.
pub fn recognize(
    folder: &Path,
    track: &TrackResponse,
    standard: &TrackPath,
    path: &TrackPath,
) -> io::Result<Option<Copy>> {
    let found = state(&locate(folder, path.as_str()))?;
    Ok(found
        .filter(|(size, saved_ms)| {
            let time = server_time(track).map(Timestamp::as_millisecond);
            *size == track.size
                && time.is_some_and(|time| time.abs_diff(*saved_ms) <= TIME_STEP_MS.unsigned_abs())
        })
        .map(|(_, saved_ms)| {
            let mut copy = describe(track, standard, path, saved_ms);
            copy.has_lyrics = lyrics_file(folder, &copy).exists();
            copy
        }))
}

pub fn taken(folder: &Path, path: &TrackPath) -> bool {
    locate(folder, path.as_str()).exists()
}

/// Puts a finished download in its place.
pub fn place(
    folder: &Path,
    draft: &Path,
    track: &TrackResponse,
    standard: &TrackPath,
    path: &TrackPath,
) -> io::Result<Copy> {
    if let Some(time) = server_time(track) {
        let times = FileTimes::new().set_modified(SystemTime::from(time));
        // Some file systems refuse. The copy's own time is what counts later.
        let _ = File::options().write(true).open(draft)?.set_times(times);
    }
    let file = locate(folder, path.as_str());
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::rename(draft, &file)?;
    let saved_ms = state(&file)?.map_or(0, |(_, saved_ms)| saved_ms);
    Ok(describe(track, standard, path, saved_ms))
}

fn lyrics_file(folder: &Path, copy: &Copy) -> PathBuf {
    locate(folder, &copy.path).with_extension("lrc")
}

fn absent(result: io::Result<()>) -> io::Result<()> {
    match result {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

/// Writes or deletes the lyrics beside the copy.
pub fn save_lyrics(folder: &Path, copy: &mut Copy, text: Option<&str>) -> io::Result<()> {
    let file = lyrics_file(folder, copy);
    match text {
        // Lyrics that someone else put there stay.
        Some(_) if !copy.has_lyrics && file.exists() => {}
        Some(text) => {
            fs::write(file, text)?;
            copy.has_lyrics = true;
        }
        None if copy.has_lyrics => {
            absent(fs::remove_file(file))?;
            copy.has_lyrics = false;
        }
        None => {}
    }
    copy.lyrics_stale = false;
    Ok(())
}

/// Deletes the copy unless someone changed it, and folders it leaves empty.
pub fn delete(folder: &Path, copy: &Copy) -> io::Result<()> {
    let file = locate(folder, &copy.path);
    if untouched(folder, copy)? {
        absent(fs::remove_file(&file))?;
    }
    if copy.has_lyrics {
        absent(fs::remove_file(lyrics_file(folder, copy)))?;
    }
    clear_folders(folder, &file);
    Ok(())
}

fn clear_folders(folder: &Path, file: &Path) {
    let parents = file.ancestors().skip(1);
    for parent in parents.take_while(|parent| *parent != folder) {
        // Fails on the first folder that still holds something.
        if fs::remove_dir(parent).is_err() {
            break;
        }
    }
}

/// Moves the copy to another folder, which may be on another drive and round times differently.
pub fn relocate(from: &Path, to: &Path, copy: &mut Copy) -> io::Result<()> {
    let source = locate(from, &copy.path);
    let target = locate(to, &copy.path);
    if target.exists() || !source.exists() {
        return Ok(());
    }
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    transfer(&source, &target)?;
    if copy.has_lyrics && lyrics_file(from, copy).exists() {
        transfer(&lyrics_file(from, copy), &lyrics_file(to, copy))?;
    }
    clear_folders(from, &source);
    if let Some((_, saved_ms)) = state(&target)? {
        copy.saved_ms = saved_ms;
    }
    Ok(())
}

fn transfer(source: &Path, target: &Path) -> io::Result<()> {
    if fs::rename(source, target).is_ok() {
        return Ok(());
    }
    let modified = fs::metadata(source)?.modified()?;
    fs::copy(source, target)?;
    let times = FileTimes::new().set_modified(modified);
    let _ = File::options().write(true).open(target)?.set_times(times);
    fs::remove_file(source)
}
