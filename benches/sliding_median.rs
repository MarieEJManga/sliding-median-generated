use criterion::{black_box, criterion_group, criterion_main, Criterion};
use sliding_median_generated::{sliding_median_btree, sliding_median_heaps};

fn benchmark_sliding_median(c: &mut Criterion) {
    let n = 200_000;
    let k = 1_000;

    let numbers: Vec<i64> = (0..n).map(|i| ((i * 7919) % 100_000) as i64).collect();

    c.bench_function("Sliding Median - Binary Heaps", |b| {
        b.iter(|| sliding_median_heaps(black_box(&numbers), black_box(k)))
    });

    c.bench_function("Sliding Median - BTreeMap", |b| {
        b.iter(|| sliding_median_btree(black_box(&numbers), black_box(k)))
    });
}

criterion_group!(benches, benchmark_sliding_median);
criterion_main!(benches);
