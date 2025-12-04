use fractional_index::FractionalIndex;

fn analyze_string_lengths(scenario: &str, insertions: usize) {
    println!("\n{}", "=".repeat(60));
    println!("Scenario: {}", scenario);
    println!("{}", "=".repeat(60));

    let mut indices = vec![FractionalIndex::default()];
    let mut lengths = vec![indices[0].to_string().len()];

    // For middle scenario, we need a second initial element
    if scenario == "middle_first_two" {
        let second = FractionalIndex::new_after(&indices[0]);
        lengths.push(second.to_string().len());
        indices.push(second);
    }

    let checkpoints = [0, 9, 99, 999, 9999, 99999, 999999, insertions.saturating_sub(1)];

    for i in 0..insertions {
        let new_index = match scenario {
            "beginning" => FractionalIndex::new_before(&indices[0]),
            "end" => FractionalIndex::new_after(indices.last().unwrap()),
            "middle_first_two" => FractionalIndex::new_between(&indices[0], &indices[1]).unwrap(),
            "random" => {
                let pos = rand::random::<usize>() % (indices.len() + 1);
                if pos == 0 {
                    FractionalIndex::new_before(&indices[0])
                } else if pos == indices.len() {
                    FractionalIndex::new_after(indices.last().unwrap())
                } else {
                    // new_between can return None if indices are not distinct
                    // This should not happen in our case, but handle it safely
                    FractionalIndex::new_between(&indices[pos - 1], &indices[pos])
                        .unwrap_or_else(|| FractionalIndex::new_after(&indices[pos - 1]))
                }
            }
            _ => panic!("Unknown scenario"),
        };

        let index_string = new_index.to_string();
        let len = index_string.len();
        lengths.push(len);

        // Print periodic updates before moving the index
        if checkpoints.contains(&i) {
            println!(
                "After {} insertions: length = {}, value = {}",
                i + 1,
                len,
                index_string
            );
        }

        match scenario {
            "beginning" => indices.insert(0, new_index),
            "end" => indices.push(new_index),
            "middle_first_two" => indices.insert(1, new_index),
            "random" => {
                let pos = rand::random::<usize>() % (indices.len() + 1);
                indices.insert(pos, new_index);
            }
            _ => {}
        }
    }

    // Statistics
    let min_len = *lengths.iter().min().unwrap();
    let max_len = *lengths.iter().max().unwrap();
    let avg_len = lengths.iter().sum::<usize>() as f64 / lengths.len() as f64;

    println!("\nStatistics:");
    println!("  Min length: {}", min_len);
    println!("  Max length: {}", max_len);
    println!("  Avg length: {:.2}", avg_len);
    println!("  Total indices: {}", indices.len());

    // Show distribution
    println!("\nLength distribution:");
    let mut distribution = std::collections::HashMap::new();
    for len in &lengths {
        *distribution.entry(*len).or_insert(0) += 1;
    }
    let mut sorted_keys: Vec<_> = distribution.keys().collect();
    sorted_keys.sort();
    for key in sorted_keys {
        let count = distribution[key];
        let percentage = (count as f64 / lengths.len() as f64) * 100.0;
        println!("  Length {}: {} ({:.1}%)", key, count, percentage);
    }

    // Show first few and last few string values
    println!("\nFirst 5 indices:");
    for (i, idx) in indices.iter().take(5).enumerate() {
        println!("  [{}] {}", i, idx.to_string());
    }

    println!("\nLast 5 indices:");
    let start = indices.len().saturating_sub(5);
    for (i, idx) in indices.iter().skip(start).enumerate() {
        println!("  [{}] {}", start + i, idx.to_string());
    }
}

fn excel_simulation_with_length_tracking_n(insertions: usize) {
    println!("\n{}", "=".repeat(60));
    println!("Scenario: Realistic Excel Usage (70% end, 20% beginning, 10% middle)");
    println!("{}", "=".repeat(60));

    let mut indices = vec![FractionalIndex::default()];
    let mut lengths = vec![indices[0].to_string().len()];
    let mut operation_types = vec!["initial".to_string()];

    let checkpoints = [0, 9, 99, 999, 9999, 99999, 999999, insertions.saturating_sub(1)];

    for i in 0..insertions {
        let rand_val = rand::random::<f64>();

        let (new_index, op_type) = if rand_val < 0.70 {
            (FractionalIndex::new_after(indices.last().unwrap()), "end")
        } else if rand_val < 0.90 {
            (FractionalIndex::new_before(&indices[0]), "beginning")
        } else {
            let pos = 1.max(rand::random::<usize>() % indices.len());
            let new_idx = FractionalIndex::new_between(&indices[pos - 1], &indices[pos])
                .unwrap_or_else(|| FractionalIndex::new_after(&indices[pos - 1]));
            (new_idx, "middle")
        };

        let index_string = new_index.to_string();
        let len = index_string.len();
        lengths.push(len);
        operation_types.push(op_type.to_string());

        if checkpoints.contains(&i) {
            println!(
                "After {} insertions: length = {}, op = {}, value = {}",
                i + 1,
                len,
                op_type,
                index_string
            );
        }

        if rand_val < 0.70 {
            indices.push(new_index);
        } else if rand_val < 0.90 {
            indices.insert(0, new_index);
        } else {
            let pos = 1.max(rand::random::<usize>() % indices.len());
            indices.insert(pos, new_index);
        }
    }

    // Statistics
    let min_len = *lengths.iter().min().unwrap();
    let max_len = *lengths.iter().max().unwrap();
    let avg_len = lengths.iter().sum::<usize>() as f64 / lengths.len() as f64;

    println!("\nStatistics:");
    println!("  Min length: {}", min_len);
    println!("  Max length: {}", max_len);
    println!("  Avg length: {:.2}", avg_len);
    println!("  Total indices: {}", indices.len());

    // Operation type distribution
    println!("\nOperation distribution:");
    let mut op_dist = std::collections::HashMap::new();
    for op in &operation_types {
        *op_dist.entry(op.as_str()).or_insert(0) += 1;
    }
    for (op, count) in &op_dist {
        let percentage = (*count as f64 / operation_types.len() as f64) * 100.0;
        println!("  {}: {} ({:.1}%)", op, count, percentage);
    }

    // Length distribution
    println!("\nLength distribution:");
    let mut distribution = std::collections::HashMap::new();
    for len in &lengths {
        *distribution.entry(*len).or_insert(0) += 1;
    }
    let mut sorted_keys: Vec<_> = distribution.keys().collect();
    sorted_keys.sort();
    for key in sorted_keys {
        let count = distribution[key];
        let percentage = (count as f64 / lengths.len() as f64) * 100.0;
        println!("  Length {}: {} ({:.1}%)", key, count, percentage);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    let n_values = if args.len() > 1 {
        // Parse N values from command line
        args[1..]
            .iter()
            .filter_map(|arg| arg.parse::<usize>().ok())
            .collect::<Vec<_>>()
    } else {
        // Default values
        vec![100, 1000, 10000, 100000]
    };

    println!("Fractional Index String Length Analysis");
    println!("========================================\n");

    for &n in &n_values {
        println!("\n\n");
        println!("{}", "█".repeat(80));
        println!("TESTING WITH N = {}", n);
        println!("{}", "█".repeat(80));

        // Test different scenarios with N insertions each
        analyze_string_lengths("beginning", n);
        analyze_string_lengths("end", n);
        analyze_string_lengths("middle_first_two", n);
        analyze_string_lengths("random", n);

        // Excel-like simulation
        excel_simulation_with_length_tracking_n(n);
    }

    println!("\n\nAnalysis complete! Run `cargo bench` to see performance benchmarks.");
}
