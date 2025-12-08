// Location: arpadata/benches/benchmark.rs

use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn code_cleaning_benchmark(c: &mut Criterion) {
    let code = r#"```python
def hello():
    print("Hello World")
```"#;

    c.bench_function("clean_code", |b| {
        b.iter(|| {
            let cleaned = code.replace("```python", "").replace("```", "");
            black_box(cleaned)
        })
    });
}

criterion_group!(benches, code_cleaning_benchmark);
criterion_main!(benches);
