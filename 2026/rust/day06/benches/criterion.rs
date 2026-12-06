use criterion::{criterion_group, criterion_main, Criterion};
use day06::{
    read_input,
    solution::{part1, part2},
};
use std::hint::black_box;

fn bench(c: &mut Criterion) {
    let input = read_input().unwrap();

    c.bench_function("day 6 part 1", |b| b.iter(|| part1(black_box(&input))));
    c.bench_function("day 6 part 2", |b| {
        b.iter(|| {
            part2(
                black_box(&input),
                black_box(2026),
                black_box((47, 30)),
                black_box((29, 59)),
                black_box((56, 35)),
            )
        })
    });
}

criterion_group!(day06, bench);
criterion_main!(day06);
