use sliding_median_generated::sliding_median_heaps;
use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut iter = input.split_whitespace();

    let n: usize = iter.next().unwrap().parse().unwrap();
    let k: usize = iter.next().unwrap().parse().unwrap();

    let numbers: Vec<i64> = iter.take(n).map(|value| value.parse().unwrap()).collect();

    let medians = sliding_median_heaps(&numbers, k);

    let output = medians
        .iter()
        .map(|value| value.to_string())
        .collect::<Vec<_>>()
        .join(" ");

    println!("{}", output);
}
