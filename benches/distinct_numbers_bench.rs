use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use distinctnumbers::distinct_numbers::{
    distinct_cardinality_by_balanced_tree_pipeline,
    distinct_cardinality_by_sorting_pipeline,
    generate_random_sequence,
};

/// Benchmark harness comparing Algorithm A (Sorting Pipeline) and
/// Algorithm B (Balanced Tree Pipeline) across varying input scales
/// up to the maximum constraint size of 200 000 elements.
fn benchmark_distinct_numbers_algorithms(criterion: &mut Criterion) {
    let scales: &[usize] = &[1_000, 10_000, 100_000, 200_000];

    // Deterministic seed for LCG sequence generator
    let seed = 9876543210u64;

    let mut group = criterion.benchmark_group("DistinctNumbers / Random Input");

    for &scale in scales {
        let sequence_stream = generate_random_sequence(scale, seed);

        // Benchmark Algorithm A (Sorting Pipeline)
        group.bench_with_input(
            BenchmarkId::new("AlgorithmA_SortingPipeline", scale),
            &sequence_stream,
            |bencher, input| {
                bencher.iter(|| {
                    // Clone the input as sorting pipeline mutates it
                    distinct_cardinality_by_sorting_pipeline(black_box(input.clone()))
                })
            },
        );

        // Benchmark Algorithm B (Balanced Tree Pipeline)
        group.bench_with_input(
            BenchmarkId::new("AlgorithmB_BalancedTreePipeline", scale),
            &sequence_stream,
            |bencher, input| {
                bencher.iter(|| {
                    distinct_cardinality_by_balanced_tree_pipeline(black_box(input))
                })
            },
        );
    }
    group.finish();
}

criterion_group!(benches, benchmark_distinct_numbers_algorithms);
criterion_main!(benches);
