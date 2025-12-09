use std::env;
use std::fs;

fn solve(input: &str) -> (i64, i64) {
    let lines: Vec<&str> = input.lines().collect();
    let rows = lines.len();
    let cols = lines.iter().map(|l| l.len()).max().unwrap_or(0);

    let grid: Vec<Vec<char>> = lines
        .iter()
        .map(|l| {
            let mut row: Vec<char> = l.chars().collect();
            row.resize(cols, ' ');
            row
        })
        .collect();

    let mut separator_cols: Vec<usize> = Vec::new();
    for c in 0..cols {
        let mut all_space = true;
        for r in 0..rows {
            if grid[r][c] != ' ' {
                all_space = false;
                break;
            }
        }
        if all_space {
            separator_cols.push(c);
        }
    }

    let mut boundaries: Vec<usize> = vec![0];
    boundaries.extend(separator_cols.iter().map(|&c| c + 1));
    boundaries.push(cols);

    let mut problems: Vec<(Vec<i64>, char)> = Vec::new();

    for i in 0..boundaries.len() - 1 {
        let start = boundaries[i];
        let end = boundaries[i + 1];
        if start >= end {
            continue;
        }

        let mut op = '+';
        for c in start..end {
            let ch = grid[rows - 1][c];
            if ch == '+' || ch == '*' {
                op = ch;
                break;
            }
        }

        let mut nums: Vec<i64> = Vec::new();
        for row in 0..rows - 1 {
            let mut num_str = String::new();
            for c in start..end {
                num_str.push(grid[row][c]);
            }
            let trimmed = num_str.trim();
            if !trimmed.is_empty() {
                if let Ok(n) = trimmed.parse::<i64>() {
                    nums.push(n);
                }
            }
        }

        if !nums.is_empty() {
            problems.push((nums, op));
        }
    }

    let mut part1: i64 = 0;
    for (nums, op) in &problems {
        let result = match op {
            '+' => nums.iter().sum(),
            '*' => nums.iter().product(),
            _ => 0,
        };
        part1 += result;
    }

    let mut part2: i64 = 0;
    for i in 0..boundaries.len() - 1 {
        let start = boundaries[i];
        let end = boundaries[i + 1];
        if start >= end {
            continue;
        }

        let mut op = '+';
        for c in start..end {
            let ch = grid[rows - 1][c];
            if ch == '+' || ch == '*' {
                op = ch;
                break;
            }
        }

        let mut nums: Vec<i64> = Vec::new();
        for c in (start..end).rev() {
            let mut num: i64 = 0;
            let mut has_digit = false;
            for r in 0..rows - 1 {
                let ch = grid[r][c];
                if ch.is_ascii_digit() {
                    num = num * 10 + (ch as i64 - '0' as i64);
                    has_digit = true;
                }
            }
            if has_digit {
                nums.push(num);
            }
        }

        if !nums.is_empty() {
            let result = match op {
                '+' => nums.iter().sum(),
                '*' => nums.iter().product(),
                _ => 0,
            };
            part2 += result;
        }
    }

    (part1, part2)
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
