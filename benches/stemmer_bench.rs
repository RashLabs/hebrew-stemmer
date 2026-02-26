use criterion::{black_box, criterion_group, criterion_main, Criterion};
use hebrew_stemmer::HebrewStemmer;

fn bench_stem_single(c: &mut Criterion) {
    let stemmer = HebrewStemmer::new();
    c.bench_function("stem_single", |b| {
        b.iter(|| stemmer.stem(black_box("והבנקים")))
    });
}

fn bench_stem_text(c: &mut Criterion) {
    let stemmer = HebrewStemmer::new();
    let text = "השותפות מתכבדת לעדכן כי ביום 22.2.2026 התקשרה עם הבורסה לניירות ערך בתל-אביב בהסכם הולכת גז טבעי ממאגר לוויתן";
    c.bench_function("stem_text", |b| {
        b.iter(|| stemmer.stem_text(black_box(text)))
    });
}

criterion_group!(benches, bench_stem_single, bench_stem_text);
criterion_main!(benches);
