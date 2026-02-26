//! # hebrew-stemmer
//!
//! A lightweight Hebrew stemmer for search engines and information retrieval.
//!
//! Implements prefix/suffix stripping for Hebrew morphology — handles the most
//! common inflection patterns without requiring a dictionary or full morphological
//! analyzer.
//!
//! ## Approach
//!
//! Hebrew is a morphologically rich language where words are built from a root
//! (typically 3 consonants) combined with patterns (mishkalim) and affixes.
//! A full morphological analyzer would need a dictionary, but a light stemmer
//! can still dramatically improve search recall by stripping:
//!
//! - **Prefixes**: ה (the), ו (and), ב (in), כ (as), ל (to), מ (from), ש (that)
//!   and common combinations (וה, שה, כש, לכש, etc.)
//! - **Suffixes**: ים (m.pl), ות (f.pl), ית (f.sg adjective), possessives, etc.
//!
//! ## Usage
//!
//! ```rust
//! use hebrew_stemmer::HebrewStemmer;
//!
//! let stemmer = HebrewStemmer::new();
//! assert_eq!(stemmer.stem("הבנקים"), "בנק");
//! assert_eq!(stemmer.stem("ובחברות"), "חבר");
//! assert_eq!(stemmer.stem("שהילדים"), "ילד");
//! ```

mod stemmer;
mod stopwords;
mod tables;

pub use stemmer::HebrewStemmer;
pub use stopwords::is_stopword;
pub use stopwords::STOPWORDS;
