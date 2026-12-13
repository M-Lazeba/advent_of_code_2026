use std::collections::{HashSet, VecDeque};
use std::io::{self, Read};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct State {
    pos: Vec<u16>,
}

impl State {
    fn new(mut positions: Vec<u16>) -> Self {
        positions.sort_unstable();
        Self { pos: positions }
    }
}

fn solve_component(adj: &[Vec<u16>], is_shelter: &[bool], robots: Vec<u16>) -> u128 {
    let start = State::new(robots);
    let mut visited: HashSet<State> = HashSet::from([start.clone()]);
    let mut queue: VecDeque<(State, u128)> = VecDeque::from([(start, 0)]);

    while let Some((curr, steps)) = queue.pop_front() {
        if curr.pos.iter().all(|&p| is_shelter[p as usize]) {
            return steps;
        }

        for i in 0..curr.pos.len() {
            let cell = curr.pos[i] as usize;

            for &next_cell in &adj[cell] {
                if curr.pos.contains(&next_cell) {
                    continue;
                }

                let mut next_pos = curr.pos.clone();
                next_pos[i] = next_cell;
                let next_state = State::new(next_pos);

                if visited.insert(next_state.clone()) {
                    queue.push_back((next_state, steps + 1));
                }
            }
        }
    }

    panic!("No valid path moves component robots into shelters");
}

fn solve_map(lines: &[&str]) -> u128 {
    let rows = lines.len();
    let cols = lines[0].len();
    let total_cells = rows * cols;

    let mut is_wall = vec![false; total_cells];
    let mut is_shelter = vec![false; total_cells];
    let mut is_robot = vec![false; total_cells];

    for (r, line) in lines.iter().enumerate() {
        for (c, ch) in line.chars().enumerate() {
            let idx = r * cols + c;
            match ch {
                '#' => is_wall[idx] = true,
                'S' => is_shelter[idx] = true,
                '@' => is_robot[idx] = true,
                '.' => {}
                other => panic!("Unexpected tile '{}' at ({}, {})", other, r, c),
            }
        }
    }

    // Build adjacency list of walkable cells
    let mut adj = vec![Vec::new(); total_cells];
    let deltas: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

    for r in 0..rows {
        for c in 0..cols {
            let idx = r * cols + c;
            if is_wall[idx] {
                continue;
            }
            for &(dr, dc) in &deltas {
                let nr = r as isize + dr;
                let nc = c as isize + dc;
                if nr >= 0 && nr < rows as isize && nc >= 0 && nc < cols as isize {
                    let nidx = nr as usize * cols + nc as usize;
                    if !is_wall[nidx] {
                        adj[idx].push(nidx as u16);
                    }
                }
            }
        }
    }

    // Partition walkable cells into connected components and solve each independently
    let mut seen = vec![false; total_cells];
    let mut map_steps: u128 = 0;

    for start_cell in 0..total_cells {
        if is_wall[start_cell] || seen[start_cell] {
            continue;
        }

        let mut comp_robots = Vec::new();
        let mut comp_shelters = 0;
        let mut comp_queue = VecDeque::from([start_cell]);
        seen[start_cell] = true;

        while let Some(u) = comp_queue.pop_front() {
            if is_robot[u] {
                comp_robots.push(u as u16);
            }
            if is_shelter[u] {
                comp_shelters += 1;
            }
            for &v in &adj[u] {
                let v_usize = v as usize;
                if !seen[v_usize] {
                    seen[v_usize] = true;
                    comp_queue.push_back(v_usize);
                }
            }
        }

        assert_eq!(
            comp_robots.len(),
            comp_shelters,
            "Component mismatch: {} robots vs {} shelters",
            comp_robots.len(),
            comp_shelters
        );

        if !comp_robots.is_empty() {
            map_steps += solve_component(&adj, &is_shelter, comp_robots);
        }
    }

    map_steps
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
            println!("Map {}: {} steps", idx + 1, steps);
            steps
        })
        .product();

    println!("Result: {}", product);
}
