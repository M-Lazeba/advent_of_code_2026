use std::collections::HashMap;
use std::io::{self, BufRead};

#[derive(Debug, Clone)]
enum Instruction {
    At(i64, i64),
    Offset { dx: i64, dy: i64, base: String },
    Between(String, String),
}

fn parse_coords(s: &str) -> (i64, i64) {
    let (x_str, y_str) = s.split_once(',').expect("Expected 'x,y' coordinates");
    let x = x_str.trim().parse().expect("Invalid x coordinate");
    let y = y_str.trim().parse().expect("Invalid y coordinate");
    (x, y)
}

fn parse_line(line: &str) -> (String, Instruction) {
    let (name, rest) = line
        .split_once(" is ")
        .expect("Expected ' is ' in instruction");

    let instruction = if let Some(coord_str) = rest.strip_prefix("at ") {
        let (x, y) = parse_coords(coord_str);
        Instruction::At(x, y)
    } else if let Some(pair_str) = rest.strip_prefix("between ") {
        let (a, b) = pair_str
            .split_once(" and ")
            .expect("Expected ' and ' in between instruction");
        Instruction::Between(a.trim().to_string(), b.trim().to_string())
    } else {
        let (offset_str, base) = rest
            .split_once(" from ")
            .expect("Expected ' from ' in offset instruction");
        let (dx, dy) = parse_coords(offset_str);
        Instruction::Offset {
            dx,
            dy,
            base: base.trim().to_string(),
        }
    };

    (name.trim().to_string(), instruction)
}

fn resolve(
    name: &str,
    instructions: &HashMap<String, Instruction>,
    memo: &mut HashMap<String, (i64, i64)>,
) -> (i64, i64) {
    if let Some(&coords) = memo.get(name) {
        return coords;
    }

    let coords = match &instructions[name] {
        Instruction::At(x, y) => (*x, *y),
        Instruction::Offset { dx, dy, base } => {
            let (bx, by) = resolve(base, instructions, memo);
            (bx + dx, by + dy)
        }
        Instruction::Between(a, b) => {
            let (ax, ay) = resolve(a, instructions, memo);
            let (bx, by) = resolve(b, instructions, memo);
            ((ax + bx) / 2, (ay + by) / 2)
        }
    };

    memo.insert(name.to_string(), coords);
    coords
}

fn main() {
    let stdin = io::stdin();
    let mut instructions: HashMap<String, Instruction> = HashMap::new();

    for line in stdin.lock().lines() {
        let line = line.expect("Failed to read line");
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let (name, instr) = parse_line(trimmed);
        instructions.insert(name, instr);
    }

    let mut memo: HashMap<String, (i64, i64)> = HashMap::new();
    let (x, y) = resolve("SHOVEL", &instructions, &mut memo);

    println!("SHOVEL {},{}", x, y);
}
