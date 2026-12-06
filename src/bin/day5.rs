use std::collections::HashSet;
use std::io::{self, Read};

#[derive(Debug, Clone)]
enum Button {
    Append(String),
    Multiply(u64),
    Divide(u64),
    Replace(String, String),
    Octal,
    Backspace,
}

impl Button {
    fn parse(token: &str) -> Self {
        let inner = token
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .unwrap_or_else(|| panic!("Invalid button format: {}", token));

        if inner == "oct" {
            Button::Octal
        } else if inner == "bksp" {
            Button::Backspace
        } else if let Some(num_str) = inner.strip_prefix('*') {
            Button::Multiply(num_str.parse().expect("Invalid multiplier"))
        } else if let Some(num_str) = inner.strip_prefix('/') {
            Button::Divide(num_str.parse().expect("Invalid divisor"))
        } else if let Some((from, to)) = inner.split_once("->") {
            Button::Replace(from.to_string(), to.to_string())
        } else {
            Button::Append(inner.to_string())
        }
    }

    fn apply(&self, current: u64) -> u64 {
        match self {
            Button::Append(digits) => {
                if current == 0 {
                    digits.parse().expect("Invalid append digits")
                } else {
                    format!("{}{}", current, digits)
                        .parse()
                        .expect("Overflow on append")
                }
            }
            Button::Multiply(factor) => current * factor,
            Button::Divide(divisor) => current / divisor,
            Button::Replace(from, to) => current
                .to_string()
                .replace(from, to)
                .parse()
                .expect("Invalid number after replace"),
            Button::Octal => format!("{:o}", current).parse().expect("Overflow on octal"),
            Button::Backspace => current / 10,
        }
    }
}

fn main() {
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .expect("Failed to read stdin");

    let buttons: Vec<Button> = input.split_whitespace().map(Button::parse).collect();

    let mut reachable: HashSet<u64> = HashSet::from([0]);
    let mut frontier: HashSet<u64> = HashSet::from([0]);

    for _step in 0..3 {
        let mut next_frontier = HashSet::new();

        for &val in &frontier {
            for btn in &buttons {
                let next_val = btn.apply(val);
                if reachable.insert(next_val) {
                    next_frontier.insert(next_val);
                }
            }
        }

        frontier = next_frontier;
    }

    let total: u64 = reachable.iter().sum();
    println!("{}", total);
}
