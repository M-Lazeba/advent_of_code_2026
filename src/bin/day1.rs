use std::collections::HashMap;
use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut counts: HashMap<i64, usize> = HashMap::new();

    for line in stdin.lock().lines() {
        let line = line.expect("Failed to read line");
        let trimmed = line.trim();

        if trimmed.is_empty() {
            continue;
        }

        let num: i64 = trimmed.parse().expect("Invalid number");
        *counts.entry(num).or_insert(0) += 1;
    }

    let mut frequencies: Vec<(i64, usize)> = counts.into_iter().collect();

    frequencies.sort_by(|a, b| b.1.cmp(&a.1));

    let product: i64 = frequencies
        .iter()
        .take(3)
        .map(|(num, _count)| num)
        .product();

    println!("{}", product);
}
