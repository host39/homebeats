//! M3U playlists with paths relative to the music folder, so the files and the playlist can
//! move to another computer or player together.

use std::collections::HashMap;

use crate::domains::library::{Track, TrackPath};

/// What an M3U file says: its name, when it has one, and its paths in order.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct M3uFile {
    pub name: Option<String>,
    pub paths: Vec<String>,
}

impl M3uFile {
    pub fn parse(text: &str) -> Self {
        let mut file = Self::default();
        for line in text.trim_start_matches('\u{feff}').lines().map(str::trim) {
            if let Some(name) = line.strip_prefix("#PLAYLIST:") {
                file.name = Some(name.trim().to_owned());
            } else if !line.is_empty() && !line.starts_with('#') {
                file.paths.push(line.to_owned());
            }
        }
        file
    }

    pub fn write<'a>(name: &str, tracks: impl Iterator<Item = &'a Track>) -> String {
        let mut text = format!("#EXTM3U\n#PLAYLIST:{name}\n");
        for track in tracks {
            let seconds = track.properties.duration_ms.div_ceil(1000);
            let label = format!("{} - {}", track.tags.artist_name(), track.title);
            // A line break in a tag would start a line of its own.
            let label = label.replace(char::is_control, " ");
            text.push_str(&format!("#EXTINF:{seconds},{label}\n{}\n", track.path));
        }
        text
    }
}

/// The library path behind each written path, or `None`. A playlist from another program names
/// files under its own folder, so the longest matching end of the path decides. Two files that
/// match equally well are no match.
pub fn find_paths<'a>(written: &[String], library: &'a [TrackPath]) -> Vec<Option<&'a TrackPath>> {
    let mut by_name: HashMap<String, Vec<&TrackPath>> = HashMap::new();
    for path in library {
        let name = path.file_name().to_lowercase();
        by_name.entry(name).or_default().push(path);
    }
    written
        .iter()
        .map(|path| {
            let path = path.replace('\\', "/").to_lowercase();
            let name = path.rsplit('/').next().unwrap_or_default();
            let scored: Vec<(usize, &TrackPath)> = by_name
                .get(name)?
                .iter()
                .map(|candidate| (common_end(&path, candidate), *candidate))
                .collect();
            let best = scored.iter().map(|(score, _)| *score).max()?;
            let mut matches = scored.iter().filter(|(score, _)| *score == best);
            let (_, found) = matches.next()?;
            matches.next().is_none().then_some(*found)
        })
        .collect()
}

/// How many folders and names the two paths share, counted from the end.
fn common_end(written: &str, candidate: &TrackPath) -> usize {
    let candidate = candidate.as_str().to_lowercase();
    written
        .rsplit('/')
        .zip(candidate.rsplit('/'))
        .take_while(|(left, right)| left == right)
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(texts: &[&str]) -> Vec<TrackPath> {
        texts
            .iter()
            .map(|text| TrackPath::new(*text).expect("valid path"))
            .collect()
    }

    #[test]
    fn reads_names_and_paths_and_skips_comments() {
        let file = M3uFile::parse(
            "\u{feff}#EXTM3U\r\n#PLAYLIST: Road Trip\r\n#EXTINF:1,A - B\r\nA/b.mp3\r\n\r\n",
        );
        assert_eq!(file.name.as_deref(), Some("Road Trip"));
        assert_eq!(file.paths, ["A/b.mp3"]);
    }

    #[test]
    fn finds_files_below_another_programs_folder() {
        let library = paths(&["Abba/Gold/01 Hit.mp3", "Queen/Gold/01 Hit.mp3", "x.flac"]);
        let written = [
            "C:\\Music\\queen\\Gold\\01 hit.mp3",
            "../x.flac",
            "01 Hit.mp3",
            "gone.mp3",
        ]
        .map(str::to_owned);
        assert_eq!(
            find_paths(&written, &library),
            [Some(&library[1]), Some(&library[2]), None, None],
            "an ambiguous name is no match"
        );
    }
}
