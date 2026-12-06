use std::collections::{HashMap, HashSet};
use std::io::{self, BufRead};

fn apply_orientation(r: isize, c: isize, orientation: usize) -> (isize, isize) {
    match orientation {
        0 => (r, c),
        1 => (c, -r),
        2 => (-r, -c),
        3 => (-c, r),
        4 => (r, -c),
        5 => (-c, -r),
        6 => (-r, c),
        7 => (c, r),
        _ => unreachable!(),
    }
}

fn build_local_grid(adj: &HashMap<u64, Vec<u64>>) -> HashMap<u64, (isize, isize)> {
    let mut visited: HashSet<u64> = HashSet::new();
    let mut grid: Vec<Vec<u64>> = Vec::new();

    // 1. Pick any corner (degree 2) as top-left (0, 0)
    let start_corner = *adj
        .iter()
        .find(|(_, neighbors)| neighbors.len() == 2)
        .map(|(id, _)| id)
        .expect("No corner node found");

    // 2. Walk along one border edge until the next corner to form Row 0
    let mut first_row = vec![start_corner];
    visited.insert(start_corner);

    let mut curr = adj[&start_corner][0];
    while adj[&curr].len() == 3 {
        first_row.push(curr);
        visited.insert(curr);

        curr = *adj[&curr]
            .iter()
            .find(|&&n| !visited.contains(&n) && adj[&n].len() <= 3)
            .expect("Broken top border");
    }
    first_row.push(curr);
    visited.insert(curr);

    let cols = first_row.len();
    grid.push(first_row);

    // 3. Build subsequent rows downward until all nodes are placed
    while visited.len() < adj.len() {
        let prev_row = grid.last().unwrap();
        let mut next_row = Vec::with_capacity(cols);

        for &above in prev_row {
            let below = *adj[&above]
                .iter()
                .find(|&&n| !visited.contains(&n))
                .expect("Missing downward neighbor");
            visited.insert(below);
            next_row.push(below);
        }

        grid.push(next_row);
    }

    // 4. Map each node ID to its local (row, col) coordinates
    let mut coords = HashMap::with_capacity(adj.len());
    for (r, row) in grid.iter().enumerate() {
        for (c, &id) in row.iter().enumerate() {
            coords.insert(id, (r as isize, c as isize));
        }
    }

    coords
}

fn main() {
    let stdin = io::stdin();
    let mut adj: HashMap<u64, Vec<u64>> = HashMap::new();

    for line in stdin.lock().lines() {
        let line = line.expect("Failed to read line");
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let (src_str, dsts_str) = trimmed.split_once('-').expect("Expected '-' separator");
        let src: u64 = src_str.parse().expect("Invalid source node ID");

        for dst_str in dsts_str.split(',') {
            let dst: u64 = dst_str.trim().parse().expect("Invalid target node ID");
            adj.entry(src).or_default().push(dst);
            adj.entry(dst).or_default().push(src);
        }
    }

    let local_coords = build_local_grid(&adj);

    let anchors: [(u64, (isize, isize)); 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

    let (id1, (target_x1, target_y1)) = anchors[0];
    let (r1, c1) = local_coords[&id1];

    let (winning_orientation, dx, dy) = (0..8)
        .find_map(|orientation| {
            let (tr1, tc1) = apply_orientation(r1, c1, orientation);
            let dx = target_x1 - tr1;
            let dy = target_y1 - tc1;

            let all_match = anchors.iter().all(|&(id, (tx, ty))| {
                let (r, c) = local_coords[&id];
                let (tr, tc) = apply_orientation(r, c, orientation);
                tr + dx == tx && tc + dy == ty
            });

            if all_match {
                Some((orientation, dx, dy))
            } else {
                None
            }
        })
        .expect("No valid rotation/reflection matches all 3 anchors");

    let (r_target, c_target) = local_coords[&2026];
    let (tr, tc) = apply_orientation(r_target, c_target, winning_orientation);
    let final_x = tr + dx;
    let final_y = tc + dy;

    println!("{},{}", final_x, final_y);
}
