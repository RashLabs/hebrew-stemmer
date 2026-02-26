//! Hebrew stopwords — common function words with no discriminative value.

use std::collections::HashSet;
use std::sync::LazyLock;

/// Set of Hebrew stopwords for fast lookup.
pub static STOPWORDS: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    STOPWORD_LIST.iter().copied().collect()
});

/// Check if a word is a Hebrew stopword.
pub fn is_stopword(word: &str) -> bool {
    STOPWORDS.contains(word)
}

static STOPWORD_LIST: &[&str] = &[
    // Pronouns
    "אני", "אתה", "את", "הוא", "היא", "אנחנו", "אנו", "אתם", "אתן", "הם", "הן",
    "זה", "זו", "זאת", "אלה", "אלו",
    "עצמו", "עצמה", "עצמם", "עצמן", "עצמי", "עצמך",
    // Prepositions / particles
    "של", "על", "אל", "עם", "בין", "לפני", "אחרי", "תחת", "מעל", "מתחת",
    "ליד", "נגד", "בתוך", "מחוץ", "סביב", "כלפי", "אצל", "בעד", "למען",
    "עד", "מן", "אך", "רק", "אף", "כבר", "עוד", "פה", "שם", "כאן",
    "אז", "עתה", "כעת", "היום", "אתמול", "מחר",
    // Conjunctions
    "כי", "גם", "או", "אם", "אבל", "אלא", "אולם", "לכן", "משום",
    "כדי", "למרות", "בגלל", "מפני", "כאשר", "כשם", "הרי",
    // Copula / existence
    "יש", "אין", "היה", "היתה", "היו", "יהיה", "תהיה", "יהיו",
    // Negation / affirmation
    "לא", "כן", "לו", "לה", "לי", "לך", "להם", "להן", "לנו",
    // Quantifiers
    "כל", "כולם", "כולן", "הכל", "שום", "כמה", "הרבה", "מעט", "קצת",
    "רוב", "מרבית", "חלק", "כלשהו", "כלשהי", "מספר",
    "אחד", "אחת", "שני", "שתי", "שניהם", "שתיהן",
    // Question words
    "מה", "מי", "איך", "למה", "מדוע", "מתי", "איפה", "היכן", "האם",
    // Relative
    "אשר", "כפי",
    // Common low-information
    "דבר", "דברים", "מאוד", "ביותר", "יותר", "פחות", "כך", "כזה", "כזו",
    "בכך", "לכך", "מכך",
    // Legal / regulatory
    "סעיף", "תקנה", "חוק", "פרק", "לפי", "בהתאם", "כאמור", "להלן", "לעיל",
    "האמור", "האמורה", "האמורים", "דין", "תחולה",
];
