use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use fractional_index::FractionalIndex;

fn random_insertions(c: &mut Criterion) {
    let mut group = c.benchmark_group("random_insertions");

    for size in [100, 500, 1000, 2000].iter() {
        group.bench_with_input(BenchmarkId::from_parameter(size), size, |b, &size| {
            b.iter(|| {
                let mut indices = vec![FractionalIndex::default()];

                for _ in 0..size {
                    let insert_pos = rand::random::<usize>() % (indices.len() + 1);

                    let new_index = if insert_pos == 0 {
                        FractionalIndex::new_before(&indices[0])
                    } else if insert_pos == indices.len() {
                        FractionalIndex::new_after(indices.last().unwrap())
                    } else {
                        FractionalIndex::new_between(&indices[insert_pos - 1], &indices[insert_pos])
                            .unwrap()
                    };

                    indices.insert(insert_pos, new_index);
                }

                black_box(indices)
            });
        });
    }

    group.finish();
}

fn bulk_beginning_insertions(c: &mut Criterion) {
    let mut group = c.benchmark_group("bulk_beginning_insertions");

    for bulk_size in [100, 500, 1000, 2000].iter() {
        group.bench_with_input(
            BenchmarkId::from_parameter(bulk_size),
            bulk_size,
            |b, &bulk_size| {
                b.iter(|| {
                    // Create 5 random initial indices
                    let mut indices = vec![FractionalIndex::default()];
                    for _ in 0..4 {
                        let pos = rand::random::<usize>() % (indices.len() + 1);
                        let new_index = if pos == 0 {
                            FractionalIndex::new_before(&indices[0])
                        } else if pos == indices.len() {
                            FractionalIndex::new_after(indices.last().unwrap())
                        } else {
                            FractionalIndex::new_between(&indices[pos - 1], &indices[pos]).unwrap()
                        };
                        indices.insert(pos, new_index);
                    }

                    // Now insert bulk_size elements at the beginning
                    for _ in 0..bulk_size {
                        let new_index = FractionalIndex::new_before(&indices[0]);
                        indices.insert(0, new_index);
                    }

                    black_box(indices)
                });
            },
        );
    }

    group.finish();
}

fn bulk_end_insertions(c: &mut Criterion) {
    let mut group = c.benchmark_group("bulk_end_insertions");

    for bulk_size in [100, 500, 1000, 2000].iter() {
        group.bench_with_input(
            BenchmarkId::from_parameter(bulk_size),
            bulk_size,
            |b, &bulk_size| {
                b.iter(|| {
                    // Create 5 random initial indices
                    let mut indices = vec![FractionalIndex::default()];
                    for _ in 0..4 {
                        let pos = rand::random::<usize>() % (indices.len() + 1);
                        let new_index = if pos == 0 {
                            FractionalIndex::new_before(&indices[0])
                        } else if pos == indices.len() {
                            FractionalIndex::new_after(indices.last().unwrap())
                        } else {
                            FractionalIndex::new_between(&indices[pos - 1], &indices[pos]).unwrap()
                        };
                        indices.insert(pos, new_index);
                    }

                    // Now insert bulk_size elements at the end
                    for _ in 0..bulk_size {
                        let new_index = FractionalIndex::new_after(indices.last().unwrap());
                        indices.push(new_index);
                    }

                    black_box(indices)
                });
            },
        );
    }

    group.finish();
}

fn alternating_beginning_end(c: &mut Criterion) {
    let mut group = c.benchmark_group("alternating_beginning_end");

    for size in [100, 500, 1000].iter() {
        group.bench_with_input(BenchmarkId::from_parameter(size), size, |b, &size| {
            b.iter(|| {
                let mut indices = vec![FractionalIndex::default()];

                for i in 0..size {
                    let new_index = if i % 2 == 0 {
                        FractionalIndex::new_before(&indices[0])
                    } else {
                        FractionalIndex::new_after(indices.last().unwrap())
                    };

                    if i % 2 == 0 {
                        indices.insert(0, new_index);
                    } else {
                        indices.push(new_index);
                    }
                }

                black_box(indices)
            });
        });
    }

    group.finish();
}

fn repeated_middle_insertions(c: &mut Criterion) {
    let mut group = c.benchmark_group("repeated_middle_insertions");

    for size in [100, 500, 1000].iter() {
        group.bench_with_input(BenchmarkId::from_parameter(size), size, |b, &size| {
            b.iter(|| {
                let mut indices = vec![
                    FractionalIndex::default(),
                    FractionalIndex::new_after(&FractionalIndex::default()),
                ];

                // Always insert in the middle (between first and second element)
                for _ in 0..size {
                    let new_index =
                        FractionalIndex::new_between(&indices[0], &indices[1]).unwrap();
                    indices.insert(1, new_index);
                }

                black_box(indices)
            });
        });
    }

    group.finish();
}

fn sequential_block_insertions(c: &mut Criterion) {
    let mut group = c.benchmark_group("sequential_block_insertions");

    group.bench_function("10_blocks_of_100", |b| {
        b.iter(|| {
            let mut indices = vec![FractionalIndex::default()];

            // Create 10 blocks, each with 100 insertions
            for _ in 0..10 {
                // Pick a random position for this block
                let block_pos = rand::random::<usize>() % (indices.len() + 1);

                // Insert 100 items at this position
                for _ in 0..100 {
                    let new_index = if block_pos == 0 {
                        FractionalIndex::new_before(&indices[block_pos])
                    } else if block_pos >= indices.len() {
                        FractionalIndex::new_after(indices.last().unwrap())
                    } else {
                        FractionalIndex::new_between(
                            &indices[block_pos - 1],
                            &indices[block_pos],
                        )
                        .unwrap()
                    };
                    indices.insert(block_pos, new_index);
                }
            }

            black_box(indices)
        });
    });

    group.finish();
}

fn index_string_length_growth(c: &mut Criterion) {
    let mut group = c.benchmark_group("index_string_length");

    group.bench_function("1000_beginning_insertions", |b| {
        b.iter(|| {
            let mut indices = vec![FractionalIndex::default()];
            let mut lengths = Vec::new();

            for _ in 0..1000 {
                let new_index = FractionalIndex::new_before(&indices[0]);
                lengths.push(new_index.to_string().len());
                indices.insert(0, new_index);
            }

            black_box((indices, lengths))
        });
    });

    group.bench_function("1000_end_insertions", |b| {
        b.iter(|| {
            let mut indices = vec![FractionalIndex::default()];
            let mut lengths = Vec::new();

            for _ in 0..1000 {
                let new_index = FractionalIndex::new_after(indices.last().unwrap());
                lengths.push(new_index.to_string().len());
                indices.push(new_index);
            }

            black_box((indices, lengths))
        });
    });

    group.bench_function("1000_middle_insertions", |b| {
        b.iter(|| {
            let mut indices = vec![
                FractionalIndex::default(),
                FractionalIndex::new_after(&FractionalIndex::default()),
            ];
            let mut lengths = Vec::new();

            for _ in 0..1000 {
                let new_index = FractionalIndex::new_between(&indices[0], &indices[1]).unwrap();
                lengths.push(new_index.to_string().len());
                indices.insert(1, new_index);
            }

            black_box((indices, lengths))
        });
    });

    group.finish();
}

fn realistic_excel_simulation(c: &mut Criterion) {
    let mut group = c.benchmark_group("realistic_excel_simulation");

    group.bench_function("excel_like_pattern", |b| {
        b.iter(|| {
            let mut indices = vec![FractionalIndex::default()];

            // Simulate Excel usage pattern:
            // 70% end insertions (most common - adding rows at bottom)
            // 20% beginning insertions (inserting rows at top)
            // 10% middle insertions (inserting rows between existing)
            for _ in 0..1000 {
                let rand_val = rand::random::<f64>();

                let new_index = if rand_val < 0.70 {
                    // End insertion
                    FractionalIndex::new_after(indices.last().unwrap())
                } else if rand_val < 0.90 {
                    // Beginning insertion
                    FractionalIndex::new_before(&indices[0])
                } else {
                    // Middle insertion
                    let pos = 1.max(rand::random::<usize>() % indices.len());
                    FractionalIndex::new_between(&indices[pos - 1], &indices[pos]).unwrap()
                };

                if rand_val < 0.70 {
                    indices.push(new_index);
                } else if rand_val < 0.90 {
                    indices.insert(0, new_index);
                } else {
                    let pos = 1.max(rand::random::<usize>() % indices.len());
                    indices.insert(pos, new_index);
                }
            }

            black_box(indices)
        });
    });

    group.finish();
}

criterion_group!(
    benches,
    random_insertions,
    bulk_beginning_insertions,
    bulk_end_insertions,
    alternating_beginning_end,
    repeated_middle_insertions,
    sequential_block_insertions,
    index_string_length_growth,
    realistic_excel_simulation
);
criterion_main!(benches);
