use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let grid: Vec<Vec<char>> = stdin
        .lock()
        .lines()
        .map(|line| line.expect("Failed to read line"))
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.trim().chars().collect())
        .collect();

    if grid.is_empty() {
        println!("0");
        return;
    }

    let rows = grid.len();
    let cols = grid[0].len();
    let mut square_count = 0;

    for r in 0..rows {
        for c in 0..cols {
            if grid[r][c] != '#' {
                continue;
            }

            let max_dist = (rows - 1 - r).min(cols - 1 - c);

            for i in 1..=max_dist {
                if grid[r + i][c] == '#' && grid[r][c + i] == '#' && grid[r + i][c + i] == '#' {
                    square_count += 1;
                }
            }
        }
    }

    println!("{}", square_count);
}
