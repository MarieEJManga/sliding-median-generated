# CSES Sliding Window Median (1076)

## Problem Description

Given an array of n integers and a window size k, calculate the median of every sliding window as it moves from left to right.

For an even-sized window, the median is the smaller of the two middle elements.

CSES Problem: https://cses.fi/problemset/task/1076/

## Algorithms Implemented

This project implements and compares two approaches.

### 1. Two Binary Heaps

- A max-heap stores the lower half of the window.
- A min-heap stores the upper half.
- Lazy deletion handles elements that leave the sliding window.
- The median is the maximum element of the lower half.

Time Complexity: O(n log k) amortized.

Space Complexity: O(n) worst case with lazy deletion.

### 2. Two BTreeMaps

- Two BTreeMaps store the lower and upper halves of the window.
- Frequency counts handle duplicate values.
- The lower half contains the required number of smallest elements.
- The median is the largest element in the lower half.

Time Complexity: O(n log k).

Space Complexity: O(k).

## Testing

- 40 CSES test cases passed using the Binary Heaps implementation.
- 40 CSES test cases passed using the BTreeMap implementation.
- 5 additional unit tests passed.

## Benchmark Results

Both algorithms were benchmarked using Criterion 0.5 in release mode.

Benchmark configuration:
- Number of elements: 200,000
- Window size: 1,000
- Same input data for both algorithms.

| Algorithm | Benchmark Time |
|---|---:|
| Binary Heaps | 42.693 ms |
| BTreeMap | 35.027 ms |

The BTreeMap implementation was approximately 18% faster in this benchmark on the tested environment.

These results apply to this particular input and environment.

## Project Structure

- `src/main.rs` – Program entry point and input/output handling.
- `src/lib.rs` – Both sliding median implementations and unit tests.
- `benches/sliding_median.rs` – Criterion benchmarks.
- `tests/cses_tests.rs` – Generated CSES integration tests.
- `tests/inout/` – CSES input and expected output test files.
- `sliding_median_submission.rs` – Standalone CSES submission.

## How to Run

Run the tests:

```bash
cargo test
```

Run the benchmarks:

```bash
cargo bench --bench sliding_median
```

Run the program:

```bash
cargo run --release
```

## CSES Submission

- **Problem:** Sliding Window Median (1076)
- **Language:** Rust (2021)
- **Status:** ACCEPTED
- **Submission ID:** 19586519
- **Submission link:** https://cses.fi/problemset/result/19586519/