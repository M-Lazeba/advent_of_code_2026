use std::collections::VecDeque;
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

const ALL_PIPES_MASK: u8 = (1 << 6) - 1;

const NEIGHBORS: [(isize, isize, u8, u8); 4] = [
    (-1, 0, UP, DOWN),
    (1, 0, DOWN, UP),
    (0, -1, LEFT, RIGHT),
    (0, 1, RIGHT, LEFT),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Wall,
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

/// Simple Disjoint Set Union (Union-Find) to detect premature mini-loops
struct Dsu {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl Dsu {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
        }
    }

    fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            self.parent[x] = self.find(self.parent[x]);
        }
        self.parent[x]
    }

    /// Returns Ok(component_size) if merged or loop completes full board, Err(()) on premature mini-loop
    fn union_checked(&mut self, a: usize, b: usize, total_traces: usize) -> Result<(), ()> {
        let ra = self.find(a);
        let rb = self.find(b);
        if ra == rb {
            // Closing a cycle: only legal if this cycle already includes EVERY trace tile
            if self.size[ra] < total_traces {
                return Err(());
            }
            return Ok(());
        }
        if self.size[ra] < self.size[rb] {
            self.parent[ra] = rb;
            self.size[rb] += self.size[ra];
        } else {
            self.parent[rb] = ra;
            self.size[ra] += self.size[rb];
        }
        Ok(())
    }
}

/// Runs constraint propagation and checks for contradictions or premature mini-loops.
fn propagate_and_validate(grid: &mut [Vec<Cell>], total_traces: usize) -> Result<(), ()> {
    let rows = grid.len();
    let cols = grid[0].len();

    loop {
        let mut changed = false;

        for r in 0..rows {
            for c in 0..cols {
                let Cell::Trace(old_mask) = grid[r][c] else {
                    continue;
                };
                if old_mask == 0 {
                    return Err(());
                }
                if old_mask.count_ones() == 1 {
                    continue;
                }

                let mut new_mask = old_mask;

                for &(dr, dc, my_dir, opp_dir) in &NEIGHBORS {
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

                if new_mask == 0 {
                    return Err(());
                }

                if new_mask != old_mask {
                    grid[r][c] = Cell::Trace(new_mask);
                    changed = true;
                }
            }
        }

        if !changed {
            break;
        }
    }

    // Check resolved connections with DSU to prune premature closed loops early
    let mut dsu = Dsu::new(rows * cols);
    for r in 0..rows {
        for c in 0..cols {
            let Some(pipe) = grid[r][c].resolved_pipe() else {
                continue;
            };
            let idx = r * cols + c;

            // Only check RIGHT and DOWN neighbors to avoid double-counting undirected edges
            if (pipe.dirs & RIGHT) != 0 {
                if c + 1 >= cols {
                    return Err(());
                }
                if let Some(right_pipe) = grid[r][c + 1].resolved_pipe() {
                    if (right_pipe.dirs & LEFT) == 0 {
                        return Err(());
                    }
                    dsu.union_checked(idx, idx + 1, total_traces)?;
                }
            }

            if (pipe.dirs & DOWN) != 0 {
                if r + 1 >= rows {
                    return Err(());
                }
                if let Some(down_pipe) = grid[r + 1][c].resolved_pipe() {
                    if (down_pipe.dirs & UP) == 0 {
                        return Err(());
                    }
                    dsu.union_checked(idx, idx + cols, total_traces)?;
                }
            }
        }
    }

    Ok(())
}

fn is_single_loop(grid: &[Vec<Cell>], total_traces: usize) -> bool {
    let rows = grid.len();
    let cols = grid[0].len();

    let Some((sr, sc)) = (0..rows)
        .flat_map(|r| (0..cols).map(move |c| (r, c)))
        .find(|&(r, c)| matches!(grid[r][c], Cell::Trace(_)))
    else {
        return false;
    };

    let mut visited = vec![vec![false; cols]; rows];
    let mut queue = VecDeque::from([(sr, sc)]);
    visited[sr][sc] = true;
    let mut count = 0;

    while let Some((r, c)) = queue.pop_front() {
        count += 1;
        let pipe = grid[r][c].resolved_pipe().expect("Unresolved tile at leaf");

        for &(dr, dc, my_dir, opp_dir) in &NEIGHBORS {
            if (pipe.dirs & my_dir) == 0 {
                continue;
            }
            let nr = (r as isize + dr) as usize;
            let nc = (c as isize + dc) as usize;
            let neighbor_pipe = grid[nr][nc].resolved_pipe().unwrap();
            if (neighbor_pipe.dirs & opp_dir) == 0 {
                return false;
            }
            if !visited[nr][nc] {
                visited[nr][nc] = true;
                queue.push_back((nr, nc));
            }
        }
    }

    count == total_traces
}

fn solve(mut grid: Vec<Vec<Cell>>, total_traces: usize) -> Option<Vec<Vec<Cell>>> {
    propagate_and_validate(&mut grid, total_traces).ok()?;

    // Pick the ambiguous cell with the fewest remaining candidates (MRV heuristic)
    let mut best_cell: Option<(usize, usize, u8)> = None;
    for (r, row) in grid.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate() {
            if let Cell::Trace(mask) = cell {
                let choices = mask.count_ones();
                if choices > 1 {
                    match best_cell {
                        None => best_cell = Some((r, c, mask)),
                        Some((_, _, best_mask)) if choices < best_mask.count_ones() => {
                            best_cell = Some((r, c, mask));
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    let Some((r, c, mask)) = best_cell else {
        // Every trace cell is resolved: verify they form one single connected loop
        return if is_single_loop(&grid, total_traces) {
            Some(grid)
        } else {
            None
        };
    };

    for i in 0..6 {
        if (mask & (1 << i)) != 0 {
            let mut next_grid = grid.clone();
            next_grid[r][c] = Cell::Trace(1 << i);
            if let Some(solved) = solve(next_grid, total_traces) {
                return Some(solved);
            }
        }
    }

    None
}

fn main() {
    let stdin = io::stdin();
    let initial_grid: Vec<Vec<Cell>> = stdin
        .lock()
        .lines()
        .map(|l| l.expect("Failed to read line"))
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.trim().chars().map(Cell::from_char).collect())
        .collect();

    let total_traces: usize = initial_grid
        .iter()
        .flatten()
        .filter(|cell| matches!(cell, Cell::Trace(_)))
        .count();

    let solved_grid =
        solve(initial_grid, total_traces).expect("No valid single-loop solution found");

    let total_score: u64 = solved_grid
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
