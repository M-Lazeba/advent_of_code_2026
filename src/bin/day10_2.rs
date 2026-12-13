use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::io::{self, Read};

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct State {
    pos: Vec<u16>,
}

/// Precomputes shortest wall-avoiding distance from every cell to its nearest shelter.
fn compute_shelter_distances(adj: &[Vec<u16>], is_shelter: &[bool]) -> Vec<usize> {
    let mut dist = vec![usize::MAX; adj.len()];
    let mut queue = VecDeque::new();

    for (idx, &shelter) in is_shelter.iter().enumerate() {
        if shelter {
            dist[idx] = 0;
            queue.push_back(idx);
        }
    }

    while let Some(u) = queue.pop_front() {
        let next_d = dist[u] + 1;
        for &v in &adj[u] {
            let v_usize = v as usize;
            if dist[v_usize] == usize::MAX {
                dist[v_usize] = next_d;
                queue.push_back(v_usize);
            }
        }
    }

    dist
}

fn solve_map(lines: &[&str]) -> u128 {
    let rows = lines.len();
    let cols = lines[0].len();
    let total_cells = rows * cols;

    let mut is_wall = vec![false; total_cells];
    let mut is_shelter = vec![false; total_cells];
    let mut initial_robots = Vec::new();

    for (r, line) in lines.iter().enumerate() {
        for (c, ch) in line.chars().enumerate() {
            let idx = r * cols + c;
            match ch {
                '#' => is_wall[idx] = true,
                'S' => is_shelter[idx] = true,
                '@' => initial_robots.push(idx as u16),
                '.' => {}
                other => panic!("Unexpected tile '{}' at ({}, {})", other, r, c),
            }
        }
    }

    let deltas: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
    let mut adj = vec![Vec::new(); total_cells];
    // Precomputed O(1) transition table: next_cell[dir][cell]
    let mut next_cell = vec![vec![0u16; total_cells]; 4];

    for r in 0..rows {
        for c in 0..cols {
            let idx = r * cols + c;
            if is_wall[idx] {
                continue;
            }
            for (dir, &(dr, dc)) in deltas.iter().enumerate() {
                let nr = r as isize + dr;
                let nc = c as isize + dc;
                if nr >= 0 && nr < rows as isize && nc >= 0 && nc < cols as isize {
                    let nidx = nr as usize * cols + nc as usize;
                    if !is_wall[nidx] {
                        adj[idx].push(nidx as u16);
                        next_cell[dir][idx] = nidx as u16;
                        continue;
                    }
                }
                next_cell[dir][idx] = idx as u16;
            }
        }
    }

    let shelter_dist = compute_shelter_distances(&adj, &is_shelter);
    let heuristic = |state: &State| -> usize {
        state
            .pos
            .iter()
            .map(|&p| shelter_dist[p as usize])
            .max()
            .unwrap_or(0)
    };

    let start = State {
        pos: initial_robots,
    };
    let mut best_g: HashMap<State, usize> = HashMap::from([(start.clone(), 0)]);
    let mut heap: BinaryHeap<Reverse<(usize, usize, State)>> = BinaryHeap::new();
    heap.push(Reverse((heuristic(&start), 0, start)));

    while let Some(Reverse((_f, g, curr))) = heap.pop() {
        if curr.pos.iter().all(|&p| is_shelter[p as usize]) {
            return g as u128;
        }

        if g > best_g[&curr] {
            continue;
        }

        for dir in 0..4 {
            let next_pos: Vec<u16> = curr
                .pos
                .iter()
                .map(|&p| next_cell[dir][p as usize])
                .collect();

            debug_assert!(
                {
                    let mut check = next_pos.clone();
                    check.sort_unstable();
                    check.windows(2).all(|w| w[0] != w[1])
                },
                "Unexpected robot collision detected"
            );

            let next_state = State { pos: next_pos };
            let next_g = g + 1;

            if next_g < *best_g.get(&next_state).unwrap_or(&usize::MAX) {
                let f = next_g + heuristic(&next_state);
                best_g.insert(next_state.clone(), next_g);
                heap.push(Reverse((f, next_g, next_state)));
            }
        }
    }

    panic!("No broadcast sequence guides all robots into shelters");
}

fn main() {
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .expect("Failed to read stdin");

    let normalized = input.replace("\r\n", "\n");
    let maps: Vec<Vec<&str>> = normalized
        .split("\n\n")
        .map(|block| {
            block
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .collect()
        })
        .filter(|map: &Vec<&str>| !map.is_empty())
        .collect();

    let product: u128 = maps
        .iter()
        .enumerate()
        .map(|(idx, map)| {
            let steps = solve_map(map);
            println!("Map {}: {} broadcast steps", idx + 1, steps);
            steps
        })
        .product();

    println!("Result: {}", product);
}
