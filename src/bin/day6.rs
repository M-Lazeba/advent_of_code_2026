use std::collections::{HashMap, VecDeque};
use std::io::{self, BufRead};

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

    let mut queue: VecDeque<u64> = VecDeque::new();
    let mut dist: HashMap<u64, usize> = HashMap::new();

    for (&node, neighbors) in &adj {
        if neighbors.len() == 2 {
            queue.push_back(node);
            dist.insert(node, 0);
        }
    }

    let mut center_node = 0;

    while let Some(curr) = queue.pop_front() {
        center_node = curr;
        let curr_dist = dist[&curr];

        if let Some(neighbors) = adj.get(&curr) {
            for &next in neighbors {
                if !dist.contains_key(&next) {
                    dist.insert(next, curr_dist + 1);
                    queue.push_back(next);
                }
            }
        }
    }

    println!("{}", center_node);
}
