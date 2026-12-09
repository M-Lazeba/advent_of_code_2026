use std::io::{self, BufRead};

const UP: u8 = 1 << 0;
const DOWN: u8 = 1 << 1;
const LEFT: u8 = 1 << 2;
const RIGHT: u8 = 1 << 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Pipe {
    symbol: char,
    dirs: u8,
    price: u64,
}

const PIPES: [Pipe; 6] = [
    Pipe {
        symbol: '|',
        dirs: UP | DOWN,
        price: 2,
    },
    Pipe {
        symbol: '-',
        dirs: LEFT | RIGHT,
        price: 3,
    },
    Pipe {
        symbol: 'F',
        dirs: DOWN | RIGHT,
        price: 5,
    },
    Pipe {
        symbol: '7',
        dirs: DOWN | LEFT,
        price: 7,
    },
    Pipe {
        symbol: 'L',
        dirs: UP | RIGHT,
        price: 11,
    },
    Pipe {
        symbol: 'J',
        dirs: UP | LEFT,
        price: 13,
    },
];

const ALL_PIPES_MASK: u8 = (1 << 6) - 1; // 0b0011_1111

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Wall,
    /// Bitmask of valid indices into `PIPES` (bits 0..6)
    Trace(u8),
}

impl Cell {
    fn from_char(c: char) -> Self {
        match c {
            '#' => Cell::Wall,
            '.' => Cell::Trace(ALL_PIPES_MASK),
            _ => {
                let idx = PIPES
                    .iter()
                    .position(|p| p.symbol == c)
                    .unwrap_or_else(|| panic!("Unknown tile: {}", c));
                Cell::Trace(1 << idx)
            }
        }
    }

    fn can_connect(self, dir: u8) -> bool {
        match self {
            Cell::Wall => false,
            Cell::Trace(mask) => {
                (0..6).any(|i| (mask & (1 << i)) != 0 && (PIPES[i].dirs & dir) != 0)
            }
        }
    }

    fn must_connect(self, dir: u8) -> bool {
        match self {
            Cell::Wall => false,
            Cell::Trace(mask) => {
                mask != 0 && (0..6).all(|i| (mask & (1 << i)) == 0 || (PIPES[i].dirs & dir) != 0)
            }
        }
    }

    fn resolved_pipe(self) -> Option<Pipe> {
        match self {
            Cell::Trace(mask) if mask.count_ones() == 1 => {
                Some(PIPES[mask.trailing_zeros() as usize])
            }
            _ => None,
        }
    }
}

fn main() {
    let stdin = io::stdin();
    let mut grid: Vec<Vec<Cell>> = stdin
        .lock()
        .lines()
        .map(|l| l.expect("Failed to read line"))
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.trim().chars().map(Cell::from_char).collect())
        .collect();

    let rows = grid.len();
    let cols = grid[0].len();

    let neighbors: [(isize, isize, u8, u8); 4] = [
        (-1, 0, UP, DOWN),
        (1, 0, DOWN, UP),
        (0, -1, LEFT, RIGHT),
        (0, 1, RIGHT, LEFT),
    ];

    loop {
        let mut changed = false;

        for r in 0..rows {
            for c in 0..cols {
                let Cell::Trace(old_mask) = grid[r][c] else {
                    continue;
                };

                if old_mask.count_ones() <= 1 {
                    continue;
                }

                let mut new_mask = old_mask;

                for &(dr, dc, my_dir, opp_dir) in &neighbors {
                    let nr = r as isize + dr;
                    let nc = c as isize + dc;

                    let neighbor = if nr >= 0 && nr < rows as isize && nc >= 0 && nc < cols as isize
                    {
                        grid[nr as usize][nc as usize]
                    } else {
                        Cell::Wall
                    };

                    if !neighbor.can_connect(opp_dir) {
                        for i in 0..6 {
                            if (PIPES[i].dirs & my_dir) != 0 {
                                new_mask &= !(1 << i);
                            }
                        }
                    } else if neighbor.must_connect(opp_dir) {
                        for i in 0..6 {
                            if (PIPES[i].dirs & my_dir) == 0 {
                                new_mask &= !(1 << i);
                            }
                        }
                    }
                }

                if new_mask != old_mask {
                    assert!(new_mask != 0, "Contradiction at ({}, {})", r, c);
                    grid[r][c] = Cell::Trace(new_mask);
                    changed = true;
                }
            }
        }

        if !changed {
            break;
        }
    }

    let total_score: u64 = grid
        .iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.iter().enumerate().filter_map(move |(c, &cell)| {
                cell.resolved_pipe()
                    .map(|pipe| pipe.price * (1 + (r as u64) + 1000 * (c as u64)))
            })
        })
        .sum();

    println!("{}", total_score);
}
