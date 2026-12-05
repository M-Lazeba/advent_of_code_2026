use std::io::{self, Read};
use std::iter;

fn color_index(c: char) -> i32 {
    match c {
        'r' => 1,
        'o' => 2,
        'y' => 3,
        'g' => 4,
        'b' => 5,
        'v' => 6,
        _ => panic!("Invalid rainbow character: {}", c),
    }
}

fn main() {
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .expect("Failed to read stdin");

    let pairs: Vec<(char, i32)> = iter::once('r')
        .chain(input.trim().chars())
        .map(|c| (c, color_index(c)))
        .collect();

    let total_diff: i32 = pairs
        .windows(2)
        .map(|window| {
            let (curr_char, curr_idx) = window[0];
            let (next_char, mut next_idx) = window[1];

            if next_idx <= curr_idx {
                next_idx += 6;
            }

            let diff = next_idx - curr_idx;
            println!(
                "{} ({}) -> {} ({}) = {}",
                curr_char, curr_idx, next_char, next_idx, diff
            );

            diff
        })
        .sum();

    println!("Total: {}", total_diff);
}
