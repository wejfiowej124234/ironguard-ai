//! DQN performance benchmarks

use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn benchmark_dqn_forward(c: &mut Criterion) {
    // TODO: Implement after Day 2
    c.bench_function("dqn_forward", |b| {
        b.iter(|| {
            // Benchmark code
        });
    });
}

criterion_group!(benches, benchmark_dqn_forward);
criterion_main!(benches);

