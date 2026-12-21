use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

/// Lowercase text without accents or repeated spaces: the form names are compared, sorted, and
/// searched in, so `Björk` and `bjork ` are one artist.
pub fn fold(text: &str) -> String {
    let plain: String = text
        .nfkd()
        .filter(|letter| !is_combining_mark(*letter))
        .flat_map(char::to_lowercase)
        .collect();
    plain.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The folded words of a search; a match contains every one of them.
pub fn search_terms(query: &str) -> Vec<String> {
    fold(query)
        .split(' ')
        .filter(|term| !term.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds_case_accents_and_spaces() {
        assert_eq!(fold("  Sigur  RÓS "), "sigur ros");
        assert_eq!(fold("Ｆｕｌｌ"), "full");
    }

    #[test]
    fn splits_a_search_into_terms() {
        assert_eq!(search_terms(" Björk  Jóga"), ["bjork", "joga"]);
        assert!(search_terms("  ").is_empty());
    }
}
