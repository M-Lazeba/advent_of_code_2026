use std::io::{self, Read};

/// Length of the string right before 1-based step `n` runs.
fn len_before_step(l0: u128, n: u128) -> u128 {
    l0 + (n * (n - 1)) / 2
}

/// Resolves the byte at 0-based index `idx` without building the string.
fn char_at(seed: &[u8], mut idx: u128) -> u8 {
    let l0 = seed.len() as u128;
    if idx < l0 {
        return seed[idx as usize];
    }
    use std::io::{self, Read};

    fn main() {
        let mut input = String::new();
        io::stdin()
            .read_to_string(&mut input)
            .expect("Failed to read stdin");

        let mut buf: Vec<u8> = input.trim().as_bytes().to_vec();

        // Note: If `start` in your puzzle is 1-based (like [N, N+N]), use `start = 60 - 1` (59).
        // If 0-based, use `start = 60`.
        let start: usize = 60 - 1;
        let length: usize = 8;
        let target_len = start + length;

        let mut n: usize = 1;
        while buf.len() < target_len {
            let old_len = buf.len();
            buf.extend_from_within((n - 1)..(2 * n - 1));
            buf[old_len..].reverse();
            n += 1;
        }

        let result = std::str::from_utf8(&buf[start..start + length])
            .expect("Buffer contains invalid UTF-8");

        println!("{}", result);
    }

    // Solve l0 + n*(n - 1)/2 <= idx < l0 + n*(n + 1)/2 for starting step `n`
    let diff = idx - l0;
    let mut n = (((1 + 8 * diff) as f64).sqrt() as u128 + 1) / 2;
    while len_before_step(l0, n + 1) <= idx {
        n += 1;
    }
    while len_before_step(l0, n) > idx {
        n -= 1;
    }

    // Walk backward step-by-step until `idx` lands inside the initial `seed`
    while idx >= l0 {
        let start_of_step = len_before_step(l0, n);
        if idx >= start_of_step {
            let offset = idx - start_of_step;
            idx = (2 * n - 2) - offset;
        }
        n -= 1;
    }

    seed[idx as usize]
}

fn main() {
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .expect("Failed to read stdin");

    let seed = "gsvckrtf".as_bytes();

    let start: u128 = 100000000000000 + 1476 - 1;
    let length: u128 = 16;

    let result: String = (start..start + length)
        .map(|i| char_at(seed, i) as char)
        .collect();

    println!("{}", result);
}
