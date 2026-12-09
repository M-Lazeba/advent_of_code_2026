use std::collections::HashMap;
use std::io::{self, BufRead};

#[derive(Debug, Clone)]
enum Rule {
    At {
        target: String,
        x: i64,
        y: i64,
    },
    Offset {
        target: String,
        dx: i64,
        dy: i64,
        base: String,
    },
    Between {
        target: String,
        a: String,
        b: String,
    },
}

fn parse_coords(s: &str) -> (i64, i64) {
    let (x_str, y_str) = s.split_once(',').expect("Expected 'x,y' coordinates");
    let x = x_str.trim().parse().expect("Invalid x coordinate");
    let y = y_str.trim().parse().expect("Invalid y coordinate");
    (x, y)
}

fn parse_line(line: &str) -> Rule {
    let (target, rest) = line
        .split_once(" is ")
        .expect("Expected ' is ' in instruction");
    let target = target.trim().to_string();

    if let Some(coord_str) = rest.strip_prefix("at ") {
        let (x, y) = parse_coords(coord_str);
        Rule::At { target, x, y }
    } else if let Some(pair_str) = rest.strip_prefix("between ") {
        let (a, b) = pair_str
            .split_once(" and ")
            .expect("Expected ' and ' in between instruction");
        Rule::Between {
            target,
            a: a.trim().to_string(),
            b: b.trim().to_string(),
        }
    } else {
        let (offset_str, base) = rest
            .split_once(" from ")
            .expect("Expected ' from ' in offset instruction");
        let (dx, dy) = parse_coords(offset_str);
        Rule::Offset {
            target,
            dx,
            dy,
            base: base.trim().to_string(),
        }
    }
}

/// Solves a rectangular linear system A * vars = rhs using Gauss-Jordan elimination.
/// Returns a map from variable index -> solved value for every uniquely determined variable.
fn solve_linear_system(mut matrix: Vec<Vec<f64>>, num_vars: usize) -> HashMap<usize, f64> {
    let num_eqs = matrix.len();
    let mut pivot_row = 0;
    let mut pivot_cols = Vec::new();

    for col in 0..num_vars {
        if pivot_row >= num_eqs {
            break;
        }

        // Partial pivoting: find row with largest absolute value in this column
        let mut best_row = pivot_row;
        for r in (pivot_row + 1)..num_eqs {
            if matrix[r][col].abs() > matrix[best_row][col].abs() {
                best_row = r;
            }
        }

        if matrix[best_row][col].abs() < 1e-9 {
            continue;
        }

        matrix.swap(pivot_row, best_row);
        pivot_cols.push(col);

        // Normalize pivot row so pivot becomes 1.0
        let pivot_val = matrix[pivot_row][col];
        for c in col..=num_vars {
            matrix[pivot_row][c] /= pivot_val;
        }

        // Eliminate this column from all other rows (Gauss-Jordan)
        for r in 0..num_eqs {
            if r != pivot_row && matrix[r][col].abs() > 1e-12 {
                let factor = matrix[r][col];
                for c in col..=num_vars {
                    matrix[r][c] -= factor * matrix[pivot_row][c];
                }
            }
        }

        pivot_row += 1;
    }

    // A variable is uniquely determined if its pivot row has no other non-zero coefficients
    let mut solved = HashMap::new();
    for (r, &col) in pivot_cols.iter().enumerate() {
        let has_free_vars = ((col + 1)..num_vars).any(|c| matrix[r][c].abs() > 1e-7);
        if !has_free_vars {
            solved.insert(col, matrix[r][num_vars]);
        }
    }

    solved
}

fn main() {
    let stdin = io::stdin();
    let rules: Vec<Rule> = stdin
        .lock()
        .lines()
        .map(|line| line.expect("Failed to read line"))
        .map(|line| line.trim().to_string())
        .filter(|line| !line.is_empty())
        .map(|line| parse_line(&line))
        .collect();

    // Assign each unique location name a column index 0..num_vars
    let mut name_to_id: HashMap<String, usize> = HashMap::new();
    let mut get_id = |name: &str| -> usize {
        let next_id = name_to_id.len();
        *name_to_id.entry(name.to_string()).or_insert(next_id)
    };

    for rule in &rules {
        match rule {
            Rule::At { target, .. } => {
                get_id(target);
            }
            Rule::Offset { target, base, .. } => {
                get_id(target);
                get_id(base);
            }
            Rule::Between { target, a, b } => {
                get_id(target);
                get_id(a);
                get_id(b);
            }
        }
    }

    let num_vars = name_to_id.len();
    let mut mat_x = Vec::with_capacity(rules.len());
    let mut mat_y = Vec::with_capacity(rules.len());

    for rule in &rules {
        let mut row_x = vec![0.0; num_vars + 1];
        let mut row_y = vec![0.0; num_vars + 1];

        match rule {
            Rule::At { target, x, y } => {
                let t = name_to_id[target];
                row_x[t] = 1.0;
                row_x[num_vars] = *x as f64;

                row_y[t] = 1.0;
                row_y[num_vars] = *y as f64;
            }
            Rule::Offset {
                target,
                dx,
                dy,
                base,
            } => {
                let t = name_to_id[target];
                let b = name_to_id[base];
                row_x[t] = 1.0;
                row_x[b] = -1.0;
                row_x[num_vars] = *dx as f64;

                row_y[t] = 1.0;
                row_y[b] = -1.0;
                row_y[num_vars] = *dy as f64;
            }
            Rule::Between { target, a, b } => {
                let t = name_to_id[target];
                let ia = name_to_id[a];
                let ib = name_to_id[b];
                row_x[t] = 2.0;
                row_x[ia] = -1.0;
                row_x[ib] = -1.0;

                row_y[t] = 2.0;
                row_y[ia] = -1.0;
                row_y[ib] = -1.0;
            }
        }

        mat_x.push(row_x);
        mat_y.push(row_y);
    }

    let solved_x = solve_linear_system(mat_x, num_vars);
    let solved_y = solve_linear_system(mat_y, num_vars);

    let x_id = name_to_id["X"];
    let ans_x = solved_x[&x_id].round() as i64;
    let ans_y = solved_y[&x_id].round() as i64;

    println!("X is at {},{}", ans_x, ans_y);
}
