use std::env;
use std::fs;

fn solve(input: &str) -> (i64, i64) {
    let mut total_part1: i64 = 0;
    let mut total_part2: i64 = 0;

    for line in input.lines().filter(|l| !l.is_empty()) {
        let bracket_start = line.find('[').unwrap();
        let bracket_end = line.find(']').unwrap();
        let diagram = &line[bracket_start + 1..bracket_end];

        let num_lights = diagram.len();
        let target_lights: Vec<bool> = diagram.chars().map(|c| c == '#').collect();

        // Parse buttons and joltage
        let mut buttons: Vec<Vec<usize>> = Vec::new();
        let rest = &line[bracket_end + 1..];
        let mut in_paren = false;
        let mut current = String::new();
        let mut in_brace = false;
        let mut joltage_str = String::new();

        for ch in rest.chars() {
            if in_brace {
                if ch == '}' {
                    break;
                } else {
                    joltage_str.push(ch);
                }
            } else {
                match ch {
                    '(' => {
                        in_paren = true;
                        current.clear();
                    }
                    ')' => {
                        if in_paren {
                            let indices: Vec<usize> = current
                                .split(',')
                                .map(|s| s.trim().parse().unwrap())
                                .collect();
                            buttons.push(indices);
                            in_paren = false;
                        }
                    }
                    '{' => in_brace = true,
                    _ if in_paren => current.push(ch),
                    _ => {}
                }
            }
        }

        let targets: Vec<i64> = joltage_str
            .split(',')
            .map(|s| s.trim().parse().unwrap())
            .collect();

        // Part 1: Binary brute force (toggle mode)
        let n = buttons.len();
        let mut min_presses = i64::MAX;
        for mask in 0u64..(1u64 << n) {
            let mut state = vec![false; num_lights];
            let presses = mask.count_ones() as i64;

            for (b, button) in buttons.iter().enumerate() {
                if (mask >> b) & 1 == 1 {
                    for &idx in button {
                        if idx < num_lights {
                            state[idx] = !state[idx];
                        }
                    }
                }
            }

            if state == target_lights {
                min_presses = min_presses.min(presses);
            }
        }
        total_part1 += min_presses;

        // Part 2: Linear system (additive mode)
        let p2 = solve_part2(&buttons, &targets);
        if p2 == i64::MAX {
            eprintln!("No solution for machine: {}", line);
        }
        total_part2 += p2;
    }

    (total_part1, total_part2)
}

fn solve_part2(buttons: &[Vec<usize>], targets: &[i64]) -> i64 {
    let num_buttons = buttons.len();
    let num_counters = targets.len();

    // Build augmented matrix [A | b]
    let mut aug: Vec<Vec<f64>> = vec![vec![0.0; num_buttons + 1]; num_counters];
    for (i, btn) in buttons.iter().enumerate() {
        for &j in btn {
            if j < num_counters {
                aug[j][i] = 1.0;
            }
        }
    }
    for j in 0..num_counters {
        aug[j][num_buttons] = targets[j] as f64;
    }

    // Gaussian elimination to RREF
    let mut pivot_cols = vec![];
    let mut row = 0;
    for col in 0..num_buttons {
        if row >= num_counters {
            break;
        }

        let mut pivot_row = None;
        for r in row..num_counters {
            if aug[r][col].abs() > 1e-10 {
                pivot_row = Some(r);
                break;
            }
        }

        if let Some(pr) = pivot_row {
            aug.swap(row, pr);
            pivot_cols.push(col);

            let pivot = aug[row][col];
            for c in 0..=num_buttons {
                aug[row][c] /= pivot;
            }
            for r in 0..num_counters {
                if r != row && aug[r][col].abs() > 1e-10 {
                    let factor = aug[r][col];
                    for c in 0..=num_buttons {
                        aug[r][c] -= factor * aug[row][c];
                    }
                }
            }
            row += 1;
        }
    }

    let free_vars: Vec<usize> = (0..num_buttons)
        .filter(|c| !pivot_cols.contains(c))
        .collect();

    // Use sum of targets as a safe upper bound for any variable
    let sum_targets: i64 = targets.iter().sum();
    let upper_bounds: Vec<i64> = vec![sum_targets; free_vars.len()];

    let mut best = i64::MAX;
    let mut free_vals = vec![0i64; free_vars.len()];

    enumerate_solutions(
        &aug,
        &pivot_cols,
        &free_vars,
        num_buttons,
        &upper_bounds,
        &mut free_vals,
        0,
        &mut best,
    );

    best
}

fn enumerate_solutions(
    aug: &[Vec<f64>],
    pivot_cols: &[usize],
    free_vars: &[usize],
    num_buttons: usize,
    upper_bounds: &[i64],
    free_vals: &mut [i64],
    idx: usize,
    best: &mut i64,
) {
    if idx == free_vars.len() {
        let mut x = vec![0.0; num_buttons];
        for (i, &fv) in free_vars.iter().enumerate() {
            x[fv] = free_vals[i] as f64;
        }
        for (row, &pc) in pivot_cols.iter().enumerate() {
            let mut val = aug[row][num_buttons];
            for &fv in free_vars.iter() {
                val -= aug[row][fv] * x[fv];
            }
            x[pc] = val;
        }

        let mut sum = 0i64;
        for &val in &x {
            let rounded = val.round();
            if (val - rounded).abs() > 1e-6 || rounded < -0.5 {
                return;
            }
            sum += rounded as i64;
        }

        *best = (*best).min(sum);
        return;
    }

    for val in 0..=upper_bounds[idx] {
        let current_sum: i64 = free_vals[..idx].iter().sum::<i64>() + val;
        if current_sum >= *best {
            continue;
        }
        free_vals[idx] = val;
        enumerate_solutions(aug, pivot_cols, free_vars, num_buttons, upper_bounds, free_vals, idx + 1, best);
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <input_file>", args[0]);
        std::process::exit(1);
    }

    let input = fs::read_to_string(&args[1]).expect("Failed to read input file");

    let (part1, part2) = solve(&input);
    println!("{}", part1);
    println!("{}", part2);
}
