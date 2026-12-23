use crate::shared::errors::{DomainError, DomainResult};

pub const MAX_LYRICS_BYTES: usize = 256 * 1024;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LyricLine {
    /// When the line is sung; `None` in plain lyrics.
    pub start_ms: Option<u64>,
    pub text: String,
}

/// Lyrics as LRC, the format other players read. Text without time stamps is plain lyrics.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Lyrics {
    text: String,
    lines: Vec<LyricLine>,
}

impl Lyrics {
    pub fn parse(text: &str) -> DomainResult<Self> {
        if text.len() > MAX_LYRICS_BYTES {
            return Err(DomainError::validation("These lyrics are too long.").with_field("text"));
        }
        let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
        let text = text.trim().to_owned();
        if text.is_empty() {
            return Err(DomainError::validation("These lyrics are empty.").with_field("text"));
        }
        let lines = timed_lines(&text);
        let lines = if lines.is_empty() {
            plain_lines(&text)
        } else {
            lines
        };
        Ok(Self { text, lines })
    }

    /// The LRC file's content.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// In order. Timed lyrics leave out what has no time.
    pub fn lines(&self) -> &[LyricLine] {
        &self.lines
    }

    /// The words alone, one line each.
    pub fn words(&self) -> String {
        let lines: Vec<&str> = self.lines.iter().map(|line| line.text.as_str()).collect();
        // Postgres text cannot hold NUL.
        lines.join("\n").replace('\0', "")
    }

    pub fn is_synced(&self) -> bool {
        self.lines.iter().any(|line| line.start_ms.is_some())
    }
}

fn plain_lines(text: &str) -> Vec<LyricLine> {
    text.lines()
        .filter(|line| tag(line).is_none_or(|(name, _)| !is_header(name)))
        .map(|line| LyricLine {
            start_ms: None,
            text: line.trim().to_owned(),
        })
        .collect()
}

fn timed_lines(text: &str) -> Vec<LyricLine> {
    let offset = text
        .lines()
        .filter_map(tag)
        .find(|(name, _)| name.eq_ignore_ascii_case("offset"))
        .and_then(|(_, value)| value.trim().parse::<i64>().ok())
        .unwrap_or_default();
    let mut lines = Vec::new();
    for line in text.lines() {
        // A line sung more than once carries all its times in front.
        let mut starts = Vec::new();
        let mut rest = line.trim();
        while let Some((inside, after)) = bracket(rest) {
            let Some(start) = milliseconds(inside) else {
                break;
            };
            starts.push(start);
            rest = after.trim_start();
        }
        // A positive offset shows the lyrics earlier.
        lines.extend(starts.into_iter().map(|start| LyricLine {
            start_ms: Some(start.saturating_add_signed(offset.saturating_neg())),
            text: rest.to_owned(),
        }));
    }
    lines.sort_by_key(|line| line.start_ms);
    lines
}

fn bracket(text: &str) -> Option<(&str, &str)> {
    text.strip_prefix('[')?.split_once(']')
}

/// The name and value of a `[name:value]` line.
fn tag(line: &str) -> Option<(&str, &str)> {
    let (inside, after) = bracket(line.trim())?;
    after.trim().is_empty().then(|| inside.split_once(':'))?
}

fn is_header(name: &str) -> bool {
    let known = ["al", "ar", "au", "by", "length", "offset", "re", "ti", "ve"];
    known.contains(&name.to_ascii_lowercase().as_str())
}

/// `mm:ss`, `mm:ss.xx`, `mm:ss.xxx`, or with a colon before the fraction.
fn milliseconds(stamp: &str) -> Option<u64> {
    let (minutes, rest) = stamp.split_once(':')?;
    let (seconds, fraction) = rest.split_once(['.', ':']).unwrap_or((rest, "0"));
    let number = |digits: &str| {
        let digits_only = !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit());
        digits_only.then(|| digits.parse::<u64>().ok())?
    };
    number(fraction)?;
    let thousandths: String = fraction.chars().chain("00".chars()).take(3).collect();
    let seconds = number(minutes)?
        .checked_mul(60)?
        .checked_add(number(seconds)?)?;
    seconds
        .checked_mul(1000)?
        .checked_add(number(&thousandths)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str) -> Vec<(Option<u64>, String)> {
        let lyrics = Lyrics::parse(text).expect("lyrics");
        lyrics
            .lines()
            .iter()
            .map(|line| (line.start_ms, line.text.clone()))
            .collect()
    }

    #[test]
    fn reads_every_time_of_a_line_in_order() {
        let text = "[ar:Someone]\n[00:10.5][01:02.030]Chorus\n[00:05]First\nno time";
        assert_eq!(
            lines(text),
            [
                (Some(5_000), "First".to_owned()),
                (Some(10_500), "Chorus".to_owned()),
                (Some(62_030), "Chorus".to_owned()),
            ]
        );
    }

    #[test]
    fn an_offset_moves_the_lyrics_and_never_below_zero() {
        let found = lines("[offset:+500]\n[00:00.10]One\n[00:02.00]Two");
        assert_eq!(found[0].0, Some(0));
        assert_eq!(found[1].0, Some(1_500));
    }

    #[test]
    fn text_without_times_is_plain() {
        let lyrics = Lyrics::parse("[ti:Song]\n[Chorus]\r\nLa la\n").expect("lyrics");
        assert!(!lyrics.is_synced());
        let texts: Vec<_> = lyrics.lines().iter().map(|line| &line.text).collect();
        assert_eq!(texts, ["[Chorus]", "La la"]);
        assert!(Lyrics::parse(" \n ").is_err());
        assert_eq!(milliseconds("99999999999999999999:00"), None);
    }
}
