# Fractional Index Benchmarks

Comprehensive benchmarks for the `fractional_index` library, designed to test performance in realistic Excel-like row insertion scenarios.

## Overview

This benchmark suite evaluates fractional indexing performance across various insertion patterns commonly encountered when managing ordered lists like Excel spreadsheet rows.

## Benchmark Scenarios

### 1. Random Insertions
Tests insertions at random positions throughout the list.
- **Sizes**: 100, 500, 1000, 2000 insertions
- **Use case**: General-purpose insertion performance

### 2. Bulk Beginning Insertions
Creates 5 random indices, then performs bulk insertions at the beginning.
- **Sizes**: 100, 500, 1000, 2000 bulk insertions
- **Use case**: Inserting multiple rows at the top of a spreadsheet

### 3. Bulk End Insertions
Creates 5 random indices, then performs bulk insertions at the end.
- **Sizes**: 100, 500, 1000, 2000 bulk insertions
- **Use case**: Appending multiple rows at the bottom of a spreadsheet (most common Excel pattern)

### 4. Alternating Beginning/End
Alternates between inserting at the beginning and end of the list.
- **Sizes**: 100, 500, 1000 insertions
- **Use case**: Mixed top/bottom insertion patterns

### 5. Repeated Middle Insertions
Always inserts between the first two elements.
- **Sizes**: 100, 500, 1000 insertions
- **Use case**: Stress test for repeated insertions at same position

### 6. Sequential Block Insertions
Creates 10 blocks of 100 insertions each at random positions.
- **Use case**: Batch insertion operations

### 7. Index String Length Growth
Measures how the string representation length grows with different insertion patterns.
- Tests beginning, end, and middle insertions separately
- **Size**: 1000 insertions each
- **Use case**: Understanding storage overhead in string-based systems

### 8. Realistic Excel Simulation
Simulates realistic Excel usage patterns with weighted probabilities:
- **70%** end insertions (most common - adding rows at bottom)
- **20%** beginning insertions (inserting rows at top)
- **10%** middle insertions (inserting rows between existing)
- **Size**: 1000 insertions
- **Use case**: Real-world performance estimation

## String Length Analysis

Since you're primarily interested in string lengths after insertions, run the analysis tool to see detailed statistics:

```bash
cargo run --release
```

This will output:
- String length after 1, 10, 100, and 1000 insertions
- Min, max, and average string lengths
- Length distribution percentages
- Sample index values showing the actual string representations

The analysis covers:
- **Beginning insertions**: Shows string length growth when inserting at the start
- **End insertions**: Shows string length growth when appending
- **Middle insertions**: Worst-case scenario inserting between same two indices
- **Random insertions**: Realistic mixed-position insertions
- **Excel simulation**: 70% end, 20% beginning, 10% middle insertions

## Running Performance Benchmarks

### Run all benchmarks:
```bash
cargo bench
```

### Run specific benchmark:
```bash
cargo bench --bench insertion_benchmarks -- random_insertions
cargo bench --bench insertion_benchmarks -- bulk_beginning_insertions
cargo bench --bench insertion_benchmarks -- bulk_end_insertions
cargo bench --bench insertion_benchmarks -- realistic_excel_simulation
```

### Run with specific filter:
```bash
cargo bench -- "1000"  # Only benchmarks with 1000 in the name
```

## Results Location

Benchmark results are saved in `target/criterion/` with detailed HTML reports.

## Benchmark Results

### String Length Growth Analysis

Results from running `cargo run --release -- 100 1000 10000 100000`:

**All values represent string length in characters (hex-encoded)**

| Scenario | N=100 | N=1,000 | N=10,000 | N=100,000 |
|----------|-------|---------|----------|-----------|
| **Beginning Insertions** | Avg: 3.98 chars<br/>Max: 4 chars | Avg: 10.82 chars<br/>Max: 18 chars | Avg: 81.12 chars<br/>Max: 160 chars | Avg: 784.24 chars<br/>Max: 1,566 chars |
| **End Insertions** | Avg: 3.98 chars<br/>Max: 4 chars | Avg: 10.88 chars<br/>Max: 18 chars | Avg: 81.73 chars<br/>Max: 160 chars | Avg: 785.64 chars<br/>Max: 1,568 chars |
| **Middle Insertions** (worst-case) | Avg: 5.94 chars<br/>Max: 6 chars | Avg: 12.81 chars<br/>Max: 20 chars | Avg: 83.11 chars<br/>Max: 162 chars | Avg: 786.23 chars<br/>Max: 1,568 chars |
| **Random Insertions** | Avg: 4.26 chars<br/>Max: 8 chars | Avg: 4.26 chars<br/>Max: 8 chars | Avg: 4.33 chars<br/>Max: 10 chars | Avg: 4.36 chars<br/>Max: 10 chars |
| **Realistic Excel** (70% end, 20% beginning, 10% middle) | Avg: 4.16 chars<br/>Max: 6 chars | Avg: 7.76 chars<br/>Max: 14 chars | Avg: 46.80 chars<br/>Max: 114 chars | Avg: 469.42 chars<br/>Max: 1,158 chars |

### Key Findings

1. **Random insertions scale extremely well**: Average string length stays around 4 characters even at 100,000 insertions
2. **Beginning/end insertions show linear growth**: String length grows predictably with number of insertions
3. **Middle insertions (worst-case)**: Repeatedly inserting between the same two indices shows the worst growth
4. **Realistic Excel simulation**: With mixed insertion patterns (70% end, 20% beginning, 10% middle), performance is better than pure beginning/end but worse than random

### Growth Rate Analysis

- **N=100**: All scenarios perform well (2-6 chars average)
- **N=1,000**: Beginning/end/middle show ~11-13 chars average, random stays at 4.26
- **N=10,000**: Beginning/end/middle jump to ~81-83 chars, realistic Excel at 46.8, random stays at 4.33
- **N=100,000**: Beginning/end/middle reach ~784-786 chars, realistic Excel at 469, random stays at 4.36

### Recommendations for Excel-like Applications

For spreadsheet row management:
- **Best case**: Random insertions keep indices compact (~4 chars)
- **Realistic case**: Mixed patterns result in moderate growth (~469 chars at 100k rows)
- **Consider compaction**: If your app frequently inserts at beginning/end, periodic reindexing may be beneficial after tens of thousands of operations

## Understanding the Results

- **Time**: Lower is better - measures how long each operation takes
- **Throughput**: Higher is better - measures operations per second
- **Index String Length**: Track how the fractional index representation grows

## Key Insights for Excel-like Applications

For row management in spreadsheet-like applications:

1. **End insertions** (appending rows) should be fastest and most common
2. **Beginning insertions** may show string length growth over time
3. **Middle insertions** between the same two indices repeatedly will show worst-case behavior
4. The **realistic_excel_simulation** benchmark best represents actual usage

## Dependencies

- `fractional_index`: The library being benchmarked (local path)
- `criterion`: Benchmarking framework
- `rand`: Random number generation for test scenarios
