use std::collections::HashSet;
use std::io::{self, Read};

#[derive(Debug, Clone)]
enum Button {
    Append(String),
    Multiply(u128),
    Divide(u128),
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
        let cur = current as u128;

        let next_val: u128 = match self {
            Button::Append(digits) => {
                if cur == 0 {
                    digits.parse().expect("Invalid append digits")
                } else {
                    format!("{}{}", cur, digits)
                        .parse()
                        .expect("Failed to parse appended number")
                }
            }
            Button::Multiply(factor) => cur * factor,
            Button::Divide(divisor) => cur / divisor,
            Button::Replace(from, to) => cur
                .to_string()
                .replace(from, to)
                .parse()
                .expect("Invalid number after replace"),
            Button::Octal => format!("{:o}", cur)
                .parse()
                .expect("Failed to parse octal representation"),
            Button::Backspace => cur / 10,
        };

        if next_val > 9999 {
            current
        } else {
            next_val as u64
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
    let mut frontier: Vec<u64> = vec![0];

    while let Some(val) = frontier.pop() {
        for btn in &buttons {
            let next_val = btn.apply(val);
            if reachable.insert(next_val) {
                frontier.push(next_val);
            }
        }
    }

    let total: u64 = reachable.iter().sum();
    println!("{}", total);
}
