use std::collections::HashSet;
use std::io::{self, BufRead};
use std::ops::{Add, Sub};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Point {
    r: isize,
    c: isize,
}

impl Point {
    fn new(r: isize, c: isize) -> Self {
        Self { r, c }
    }

    fn rotate_90_cw(self) -> Self {
        Self {
            r: self.c,
            c: -self.r,
        }
    }

    fn in_bounds(self, rows: isize, cols: isize) -> bool {
        self.r >= 0 && self.r < rows && self.c >= 0 && self.c < cols
    }
}

impl Add for Point {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            r: self.r + other.r,
            c: self.c + other.c,
        }
    }
}

impl Sub for Point {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self {
            r: self.r - other.r,
            c: self.c - other.c,
        }
    }
}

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

    let rows = grid.len() as isize;
    let cols = grid[0].len() as isize;

    let mut nodes: HashSet<Point> = HashSet::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, &ch) in row.iter().enumerate() {
            if ch == '#' {
                nodes.insert(Point::new(r as isize, c as isize));
            }
        }
    }

    let mut square_count = 0;

    for &p1 in &nodes {
        for &p2 in &nodes {
            let delta = p2 - p1;

            if delta.r <= 0 || delta.c < 0 {
                continue;
            }

            let perp = delta.rotate_90_cw();
            let p3 = p2 + perp;
            let p4 = p1 + perp;

            if p3.in_bounds(rows, cols)
                && p4.in_bounds(rows, cols)
                && nodes.contains(&p3)
                && nodes.contains(&p4)
            {
                square_count += 1;
            }
        }
    }

    println!("{}", square_count);
}
