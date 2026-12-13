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

    fn execute(&self, acc: i64) -> i64 {
        let should_run = match self.cond {
            None => true,
            Some(Cond::GreaterThan(y)) => acc > y,
            Some(Cond::LessThan(y)) => acc < y,
        };

        if !should_run {
            return acc;
        }

        match self.op {
            Op::Add(x) => acc + x,
            Op::SubFrom(x) => x - acc,
        }
    }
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

    let final_acc = instructions
        .iter()
        .fold(2026_i64, |acc, instr| instr.execute(acc));

    println!("{}", final_acc);
}
