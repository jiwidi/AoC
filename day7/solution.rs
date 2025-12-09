use std::env;
use std::fs;
use std::collections::HashSet;
use std::collections::HashMap;

fn solve(input: &str) -> (i64, i64) {
    let grid: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();
    let rows = grid.len();
    let cols = grid[0].len();

    let mut start_col = 0;
    for c in 0..cols {
        if grid[0][c] == 'S' {
            start_col = c;
            break;
        }
    }

    let mut beams: HashSet<usize> = HashSet::new();
    beams.insert(start_col);

    let mut part1 = 0;

    for r in 1..rows {
        let mut new_beams: HashSet<usize> = HashSet::new();

        for &col in &beams {
            if grid[r][col] == '^' {
                part1 += 1;
                if col > 0 {
                    new_beams.insert(col - 1);
                }
                if col + 1 < cols {
                    new_beams.insert(col + 1);
                }
            } else {
                new_beams.insert(col);
            }
        }

        beams = new_beams;
    }

    let mut timelines: HashMap<usize, i64> = HashMap::new();
    timelines.insert(start_col, 1);

    for r in 1..rows {
        let mut new_timelines: HashMap<usize, i64> = HashMap::new();

        for (&col, &count) in &timelines {
            if grid[r][col] == '^' {
                if col > 0 {
                    *new_timelines.entry(col - 1).or_insert(0) += count;
                }
                if col + 1 < cols {
                    *new_timelines.entry(col + 1).or_insert(0) += count;
                }
            } else {
                *new_timelines.entry(col).or_insert(0) += count;
            }
        }

        timelines = new_timelines;
    }

    let part2: i64 = timelines.values().sum();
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
