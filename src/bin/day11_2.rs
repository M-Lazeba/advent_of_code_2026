use std::io::{self, BufRead};

#[derive(Debug, Clone, Copy)]
enum Op {
    Add(i64),
    SubFrom(i64),
}

#[derive(Debug, Clone, Copy)]
enum Cond {
    GreaterThan(i64),
    LessThan(i64),
}

#[derive(Debug, Clone, Copy)]
struct Instruction {
    op: Op,
    cond: Option<Cond>,
}

impl Instruction {
    fn parse(line: &str) -> Self {
        let (op_part, cond) = match line.split_once(" if ") {
            Some((left, right)) => (left.trim(), Some(Self::parse_cond(right.trim()))),
            None => (line.trim(), None),
        };

        let rhs = op_part
            .strip_prefix("acc = ")
            .unwrap_or_else(|| panic!("Expected 'acc = ' in '{}'", line));

        let op = if let Some(val_str) = rhs.strip_prefix("acc + ") {
            let x: i64 = val_str.trim().parse().expect("Invalid number in 'acc + X'");
            Op::Add(x)
        } else if let Some(val_str) = rhs.strip_suffix(" - acc") {
            let x: i64 = val_str.trim().parse().expect("Invalid number in 'X - acc'");
            Op::SubFrom(x)
        } else {
            panic!("Unknown operation: '{}'", rhs);
        };

        Self { op, cond }
    }

    fn parse_cond(cond_str: &str) -> Cond {
        let rest = cond_str
            .strip_prefix("acc ")
            .unwrap_or_else(|| panic!("Expected 'acc ' in condition '{}'", cond_str));

        if let Some(val_str) = rest.strip_prefix("> ") {
            Cond::GreaterThan(val_str.trim().parse().expect("Invalid number after '>'"))
        } else if let Some(val_str) = rest.strip_prefix("< ") {
            Cond::LessThan(val_str.trim().parse().expect("Invalid number after '<'"))
        } else {
            panic!("Unknown condition: '{}'", cond_str);
        }
    }

    /// Maps an inclusive target interval `[lo, hi]` backward into 0, 1, or 2 valid source intervals.
    fn predecessor_intervals(&self, lo: i64, hi: i64) -> Vec<(i64, i64)> {
        let mut out = Vec::with_capacity(2);

        // Case 1: Condition existed and was FALSE (`acc` passed through unchanged)
        if let Some(cond) = self.cond {
            let skipped = match cond {
                Cond::GreaterThan(y) => (lo, hi.min(y)), // acc <= y
                Cond::LessThan(y) => (lo.max(y), hi),    // acc >= y
            };
            if skipped.0 <= skipped.1 {
                out.push(skipped);
            }
        }

        // Case 2: Operation executed (invert op first, then clamp by condition if present)
        let (inv_lo, inv_hi) = match self.op {
            Op::Add(x) => (lo - x, hi - x),
            Op::SubFrom(x) => (x - hi, x - lo),
        };

        let executed = match self.cond {
            None => (inv_lo, inv_hi),
            Some(Cond::GreaterThan(y)) => (inv_lo.max(y + 1), inv_hi), // prev > y
            Some(Cond::LessThan(y)) => (inv_lo, inv_hi.min(y - 1)),    // prev < y
        };

        if executed.0 <= executed.1 {
            out.push(executed);
        }

        out
    }
}

/// Sorts inclusive intervals `[lo, hi]` and merges any overlapping or adjacent ranges.
fn normalize_intervals(mut intervals: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    if intervals.is_empty() {
        return intervals;
    }
    intervals.sort_unstable();

    let mut merged = Vec::with_capacity(intervals.len());
    let mut current = intervals[0];

    for &(lo, hi) in &intervals[1..] {
        if lo <= current.1.saturating_add(1) {
            current.1 = current.1.max(hi);
        } else {
            merged.push(current);
            current = (lo, hi);
        }
    }
    merged.push(current);
    merged
}

fn main() {
    let stdin = io::stdin();
    let instructions: Vec<Instruction> = stdin
        .lock()
        .lines()
        .map(|l| l.expect("Failed to read line"))
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .map(|l| Instruction::parse(&l))
        .collect();

    // Start backward from the single inclusive interval [2026, 2026]
    let mut intervals: Vec<(i64, i64)> = vec![(2026, 2026)];

    for instr in instructions.iter().rev() {
        let mut next_intervals = Vec::with_capacity(intervals.len() * 2);
        for &(lo, hi) in &intervals {
            next_intervals.extend(instr.predecessor_intervals(lo, hi));
        }
        intervals = normalize_intervals(next_intervals);
    }

    let total_valid: u128 = intervals
        .iter()
        .map(|&(lo, hi)| (hi as i128 - lo as i128 + 1) as u128)
        .sum();

    println!("Disjoint intervals: {}", intervals.len());
    println!("Total valid initial values: {}", total_valid);
}
