use std::io::{self, BufRead};

fn shortest_pattern_len(barcode: &[u8]) -> usize {
    let n = barcode.len();

    'period: for len in 1..=n {
        for offset in 0..len {
            let mut expected: Option<u8> = None;

            for i in (offset..n).step_by(len) {
                let ch = barcode[i];
                if ch == b'?' {
                    continue;
                }

                match expected {
                    None => expected = Some(ch),
                    Some(prev) if prev != ch => continue 'period,
                    Some(_) => {}
                }
            }
        }

        return len;
    }

    n
}

fn main() {
    let stdin = io::stdin();
    let total_length: usize = stdin
        .lock()
        .lines()
        .map(|line| line.expect("Failed to read line"))
        .map(|line| line.trim().to_string())
        .filter(|line| !line.is_empty())
        .map(|line| shortest_pattern_len(line.as_bytes()))
        .sum();

    println!("{}", total_length);
}
