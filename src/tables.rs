//! Prefix and suffix tables for Hebrew light stemming.
//!
//! Tables are ordered longest-first for greedy matching.

/// Hebrew prefixes — ordered longest first.
/// These are functional morphemes (particles) prepended to words:
/// ה (definite article), ו (conjunction), ב (in), כ (as/like),
/// ל (to/for), מ (from), ש (that/which).
pub static PREFIXES: &[&str] = &[
    // 4-char combinations
    "וכשה", "ולכש", "וכשמ", "וכשב", "וכשל",
    // 3-char combinations
    "לכש", "כשה", "כשמ", "כשב", "כשל",
    "משה", "בשה",
    "וכה", "ולה", "ומה", "ובה", "ושה",
    // 2-char: ו + single prefix
    "וה", "וב", "וכ", "ול", "ומ", "וש",
    // 2-char: ש + single prefix
    "שה", "שב", "שכ", "של", "שמ",
    // 2-char: prefix + ה (definite article)
    "מה", "בה", "כה", "לה",
    // Single prefixes
    "ה", "ו", "ב", "כ", "ל", "מ", "ש",
];

/// Hebrew suffixes — ordered longest first.
/// These are inflectional endings for plural, feminine, possessive, etc.
pub static SUFFIXES: &[&str] = &[
    // 5-char
    "ותיהם", "ותיהן",
    // 4-char
    "תיהם", "תיהן",
    // 3-char
    "יהם", "יהן", "והם", "והן",
    "ונו", "וכם", "וכן",
    "יות",
    // 2-char
    "ים", "ות", "ית", "ני", "נו", "כם", "כן", "הם", "הן",
];

/// Minimum stem length after stripping (Hebrew roots are typically 3 letters).
pub const MIN_STEM_LEN: usize = 3;

/// Minimum word length (in chars) to attempt prefix stripping.
pub const MIN_WORD_FOR_PREFIX: usize = 4;

/// Minimum word length (in chars) to attempt suffix stripping.
pub const MIN_WORD_FOR_SUFFIX: usize = 5;
