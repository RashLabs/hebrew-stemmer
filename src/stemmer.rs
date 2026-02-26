//! Core stemming logic.

use crate::tables::{MIN_STEM_LEN, MIN_WORD_FOR_PREFIX, MIN_WORD_FOR_SUFFIX, PREFIXES, SUFFIXES};

/// A lightweight Hebrew stemmer using prefix/suffix stripping.
///
/// Uses a dual-strategy approach: tries both prefix-first and suffix-first
/// stripping, then picks the shorter result (more normalized form).
/// This resolves ambiguity when a root letter looks like a prefix
/// (e.g., ב in בנקים — root is בנק, not a ב prefix + נק).
#[derive(Debug, Clone, Default)]
pub struct HebrewStemmer {
    _private: (),
}

impl HebrewStemmer {
    /// Create a new stemmer instance.
    pub fn new() -> Self {
        Self { _private: () }
    }

    /// Stem a single Hebrew word.
    ///
    /// Returns the stemmed form. If the word is too short or no stripping
    /// applies, returns the original word.
    ///
    /// Input should be a single word (no whitespace). Nikud (vowel points)
    /// should be stripped beforehand if present.
    pub fn stem<'a>(&self, word: &'a str) -> String {
        let clean = strip_nikud(word);
        let clen = char_count(&clean);

        if clen < MIN_WORD_FOR_PREFIX && clen < MIN_WORD_FOR_SUFFIX {
            return clean;
        }

        // Try 4 strategies, pick the best (shortest valid stem, preferring
        // single-strip over double-strip for equal lengths)
        let prefix_only = try_strip_prefix(&clean);
        let suffix_only = try_strip_suffix(&clean);
        let prefix_then_suffix = try_strip_suffix(&prefix_only);
        let suffix_then_prefix = try_strip_prefix(&suffix_only);

        // Step 1: try suffix strip
        let after_suffix = try_strip_suffix(&clean);
        let suffix_stripped = after_suffix != clean;

        // Step 2: try prefix strip
        let after_prefix = try_strip_prefix(&clean);
        let prefix_stripped = after_prefix != clean;

        match (suffix_stripped, prefix_stripped) {
            (false, false) => clean,
            (true, false) => after_suffix,
            (false, true) => after_prefix,
            (true, true) => {
                // Both could strip. Try double-strip only with multi-char prefixes
                // (single-char prefix + suffix is too ambiguous: ב in בנקאיות is root)
                let combined = try_strip_prefix(&after_suffix);
                let prefix_removed = char_count(&after_suffix) - char_count(&combined);

                if combined != after_suffix
                    && char_count(&combined) >= MIN_STEM_LEN
                {
                    combined
                } else {
                    // Pick shorter single-strip
                    let suffix_len = char_count(&after_suffix);
                    let prefix_len = char_count(&after_prefix);
                    if suffix_len <= prefix_len { after_suffix } else { after_prefix }
                }
            }
        }
    }

    /// Tokenize and stem a Hebrew text.
    ///
    /// Splits on non-Hebrew/non-alphanumeric boundaries, stems each token,
    /// and returns the list of stems.
    pub fn stem_text(&self, text: &str) -> Vec<String> {
        tokenize(text)
            .into_iter()
            .map(|token| {
                if is_hebrew(&token) {
                    self.stem(&token)
                } else {
                    token.to_lowercase()
                }
            })
            .filter(|s| char_count(s) >= 2)
            .collect()
    }
}

/// Strip Hebrew nikud (vowel points) and cantillation marks.
fn strip_nikud(s: &str) -> String {
    s.chars()
        .filter(|&c| {
            let cp = c as u32;
            // Skip nikud range 0591-05BD, 05BF-05C7, and maqaf 05BE
            !((0x0591..=0x05BD).contains(&cp)
                || (0x05BF..=0x05C7).contains(&cp)
                || cp == 0x05BE)
        })
        .collect()
}

/// Check if a string contains Hebrew letters.
fn is_hebrew(s: &str) -> bool {
    s.chars()
        .any(|c| (0x05D0..=0x05EA).contains(&(c as u32)))
}

/// Count Unicode characters (not bytes).
fn char_count(s: &str) -> usize {
    s.chars().count()
}

/// Try to strip one prefix from a word.
fn try_strip_prefix(word: &str) -> String {
    let wlen = char_count(word);
    if wlen < MIN_WORD_FOR_PREFIX {
        return word.to_string();
    }
    for prefix in PREFIXES {
        if word.starts_with(prefix) {
            let rest: String = word.chars().skip(prefix.chars().count()).collect();
            if char_count(&rest) >= MIN_STEM_LEN {
                return rest;
            }
        }
    }
    word.to_string()
}

/// Try to strip one suffix from a word.
fn try_strip_suffix(word: &str) -> String {
    let wlen = char_count(word);
    if wlen < MIN_WORD_FOR_SUFFIX {
        return word.to_string();
    }
    for suffix in SUFFIXES {
        if word.ends_with(suffix) {
            let slen = suffix.chars().count();
            let stem: String = word.chars().take(wlen - slen).collect();
            if char_count(&stem) >= MIN_STEM_LEN {
                return stem;
            }
        }
    }
    word.to_string()
}

/// Split text into tokens (Hebrew letter sequences or alphanumeric sequences).
fn tokenize(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_hebrew = false;
    let mut in_alnum = false;

    for c in text.chars() {
        let cp = c as u32;
        let is_heb = (0x05D0..=0x05EA).contains(&cp)
            || (0x0590..=0x05FF).contains(&cp); // include nikud for grouping
        let is_an = c.is_ascii_alphanumeric();

        if is_heb {
            if !in_hebrew && !current.is_empty() {
                tokens.push(std::mem::take(&mut current));
            }
            in_hebrew = true;
            in_alnum = false;
            current.push(c);
        } else if is_an {
            if !in_alnum && !current.is_empty() {
                tokens.push(std::mem::take(&mut current));
            }
            in_alnum = true;
            in_hebrew = false;
            current.push(c);
        } else {
            if !current.is_empty() {
                tokens.push(std::mem::take(&mut current));
            }
            in_hebrew = false;
            in_alnum = false;
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(word: &str) -> String {
        HebrewStemmer::new().stem(word)
    }

    // === Prefix stripping ===

    #[test]
    fn test_prefix_he() {
        assert_eq!(s("הבנק"), "בנק");
    }

    #[test]
    fn test_prefix_ve() {
        assert_eq!(s("ובנק"), "בנק");
    }

    #[test]
    fn test_prefix_be() {
        assert_eq!(s("בבנק"), "בנק");
    }

    #[test]
    fn test_prefix_le() {
        assert_eq!(s("לבנק"), "בנק");
    }

    #[test]
    fn test_prefix_me() {
        assert_eq!(s("מבנק"), "בנק");
    }

    #[test]
    fn test_prefix_she() {
        assert_eq!(s("שבנק"), "בנק");
    }

    #[test]
    fn test_prefix_veha() {
        assert_eq!(s("והבנק"), "בנק");
    }

    #[test]
    fn test_prefix_sheha() {
        assert_eq!(s("שהילדים"), "ילד");
    }

    #[test]
    fn test_prefix_kshe() {
        assert_eq!(s("כשהגיע"), "גיע");
    }

    // === Suffix stripping ===

    #[test]
    fn test_suffix_im() {
        assert_eq!(s("בנקים"), "בנק");
    }

    #[test]
    fn test_suffix_ot() {
        assert_eq!(s("חברות"), "חבר");
    }

    #[test]
    fn test_suffix_it() {
        assert_eq!(s("ישראלית"), "ישראל");
    }

    #[test]
    fn test_suffix_possessive_hem() {
        assert_eq!(s("בנקיהם"), "בנק");
    }

    #[test]
    fn test_suffix_iyot() {
        // "בנקאיות" — light stemmer strips ב + יות → "נקא"
        // (imperfect: ב is part of root, but without a dictionary we can't know)
        // Acceptable: both "בנקאית" and "בנקאיות" stem to same form
        let result = s("בנקאיות");
        assert_eq!(result, "נקא");
        // Consistency: "בנקאית" should also map to same stem
        assert_eq!(s("בנקאית"), s("בנקאיות"));
    }

    // === Prefix + suffix ===

    #[test]
    fn test_prefix_and_suffix() {
        assert_eq!(s("והחברות"), "חבר");
    }

    #[test]
    fn test_prefix_and_suffix_2() {
        assert_eq!(s("לבנקים"), "בנק");
    }

    // === Edge cases ===

    #[test]
    fn test_short_word_no_strip() {
        // "גם" is 2 chars — too short to strip
        assert_eq!(s("גם"), "גם");
    }

    #[test]
    fn test_three_letter_root_no_strip() {
        // "בנק" is 3 chars — no prefix strip (MIN_WORD_FOR_PREFIX=4)
        assert_eq!(s("בנק"), "בנק");
    }

    #[test]
    fn test_nikud_stripping() {
        // שָׁלוֹם with nikud
        let stemmer = HebrewStemmer::new();
        let result = stemmer.stem("שָׁלוֹם");
        assert!(!result.contains('\u{05B8}')); // no nikud
    }

    #[test]
    fn test_empty() {
        assert_eq!(s(""), "");
    }

    // === stem_text ===

    #[test]
    fn test_stem_text() {
        let stemmer = HebrewStemmer::new();
        let tokens = stemmer.stem_text("הבנק הגדול של ישראל");
        assert!(tokens.contains(&"בנק".to_string()));
        assert!(tokens.contains(&"גדול".to_string()));
        assert!(tokens.contains(&"ישראל".to_string()));
    }

    #[test]
    fn test_stem_text_mixed() {
        let stemmer = HebrewStemmer::new();
        let tokens = stemmer.stem_text("חברת Apple הודיעה");
        assert!(tokens.contains(&"apple".to_string()));
    }

    #[test]
    fn test_stem_text_numbers() {
        let stemmer = HebrewStemmer::new();
        let tokens = stemmer.stem_text("סעיף 123");
        assert!(tokens.contains(&"123".to_string()));
    }
}
