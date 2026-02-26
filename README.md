# hebrew-stemmer 🇮🇱

A lightweight Hebrew stemmer for search engines and information retrieval, written in Rust.

## Why?

Hebrew is a morphologically rich language. Search engines like Qdrant, Meilisearch, and Elasticsearch use Snowball stemmers — but **Snowball has no Hebrew algorithm**. This means Hebrew BM25/lexical search is effectively broken: words must match in their exact inflected form.

`hebrew-stemmer` fixes this with a fast, zero-dependency light stemmer that strips common Hebrew prefixes and suffixes.

## What it does

Strips Hebrew morphological affixes:

- **Prefixes**: ה (the), ו (and), ב (in), כ (as), ל (to), מ (from), ש (that), and combinations (וה, שה, כש, לכש, etc.)
- **Suffixes**: ים (m.pl), ות (f.pl), ית (f.sg), possessives (יהם, יהן, כם, כן, etc.)
- **Nikud**: Strips vowel points and cantillation marks

## Usage

```rust
use hebrew_stemmer::HebrewStemmer;

let stemmer = HebrewStemmer::new();

// Single word stemming
assert_eq!(stemmer.stem("הבנקים"), "בנק");    // the+banks → bank
assert_eq!(stemmer.stem("ובחברות"), "חבר");    // and+in+companies → company root
assert_eq!(stemmer.stem("שהילדים"), "ילד");    // that+the+children → child
assert_eq!(stemmer.stem("לבנקים"), "בנק");     // to+banks → bank

// Text tokenization + stemming
let tokens = stemmer.stem_text("הבנק הגדול של ישראל");
// → ["בנק", "גדול", "ישראל"]

// Stopword checking
use hebrew_stemmer::is_stopword;
assert!(is_stopword("של"));
assert!(!is_stopword("בנק"));
```

## Performance

| Benchmark | Time |
|-----------|------|
| Single word (`והבנקים`) | ~520 ns |
| Full sentence (17 words) | ~7.8 µs |

Zero allocations for the stemming tables. No external dependencies.

## Limitations

This is a **light stemmer**, not a full morphological analyzer:

- ~60-70% accuracy compared to dictionary-based approaches
- Can't distinguish root letters from prefix particles (e.g., ב in בנק vs. ב as "in")
- No root extraction (3-letter root pattern matching)
- No dictionary lookup

For higher accuracy, consider [HebPipe](https://github.com/amir-zeldes/HebPipe), [YAP](https://github.com/OnlpLab/yap), or [Dicta](https://dicta.org.il/).

For search engine use cases (BM25, keyword search), the light stemmer provides a **massive improvement** over no stemming at all.

## Integration targets

This crate is designed to be integrated into:

- [`rust-stemmers`](https://github.com/CurrySoftware/rust-stemmers) — adds Hebrew to the Snowball stemmer collection
- [`charabia`](https://github.com/meilisearch/charabia) — Meilisearch's tokenizer (used by Qdrant)
- Any Rust search engine needing Hebrew support

## License

MIT
