use std::env;
use std::fs;

fn solve(input: &str) -> (i64, i64) {
    let parts: Vec<&str> = input.split("\n\n").collect();
    let ranges_str = parts[0];
    let ingredients_str = parts[1];

    let ranges: Vec<(i64, i64)> = ranges_str
        .lines()
        .map(|line| {
            let nums: Vec<i64> = line.split('-').map(|n| n.parse().unwrap()).collect();
            (nums[0], nums[1])
        })
        .collect();

    let ingredients: Vec<i64> = ingredients_str
        .lines()
        .filter(|s| !s.is_empty())
        .map(|line| line.parse().unwrap())
        .collect();

    let mut part1 = 0;
    for &id in &ingredients {
        for &(start, end) in &ranges {
            if id >= start && id <= end {
                part1 += 1;
                break;
            }
        }
    }

    let mut sorted_ranges = ranges.clone();
    sorted_ranges.sort_by_key(|r| r.0);

    let mut merged: Vec<(i64, i64)> = Vec::new();
    for (start, end) in sorted_ranges {
        if let Some(last) = merged.last_mut() {
            if start <= last.1 + 1 {
                last.1 = last.1.max(end);
            } else {
                merged.push((start, end));
            }
        } else {
            merged.push((start, end));
        }
    }

    let part2: i64 = merged.iter().map(|(s, e)| e - s + 1).sum();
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
