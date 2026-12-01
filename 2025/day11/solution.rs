use std::env;
use std::fs;
use std::collections::HashMap;

fn count_paths<'a>(
    node: &'a str,
    graph: &HashMap<&'a str, Vec<&'a str>>,
    memo: &mut HashMap<&'a str, i64>,
) -> i64 {
    if node == "out" {
        return 1;
    }

    if let Some(&cached) = memo.get(node) {
        return cached;
    }

    let count = match graph.get(node) {
        Some(neighbors) => {
            neighbors.iter().map(|n| count_paths(n, graph, memo)).sum()
        }
        None => 0,
    };

    memo.insert(node, count);
    count
}

fn count_paths_with_required<'a>(
    node: &'a str,
    has_dac: bool,
    has_fft: bool,
    graph: &HashMap<&'a str, Vec<&'a str>>,
    memo: &mut HashMap<(&'a str, bool, bool), i64>,
) -> i64 {
    let has_dac = has_dac || node == "dac";
    let has_fft = has_fft || node == "fft";

    if node == "out" {
        return if has_dac && has_fft { 1 } else { 0 };
    }

    let key = (node, has_dac, has_fft);
    if let Some(&cached) = memo.get(&key) {
        return cached;
    }

    let count = match graph.get(node) {
        Some(neighbors) => {
            neighbors.iter()
                .map(|n| count_paths_with_required(n, has_dac, has_fft, graph, memo))
                .sum()
        }
        None => 0,
    };

    memo.insert(key, count);
    count
}

fn solve(input: &str) -> (i64, i64) {
    let mut graph: HashMap<&str, Vec<&str>> = HashMap::new();

    for line in input.lines().filter(|l| !l.is_empty()) {
        let parts: Vec<&str> = line.split(':').collect();
        let node = parts[0].trim();
        let outputs: Vec<&str> = parts[1].trim().split_whitespace().collect();
        graph.insert(node, outputs);
    }

    let mut memo: HashMap<&str, i64> = HashMap::new();
    let part1 = count_paths("you", &graph, &mut memo);

    let mut memo2: HashMap<(&str, bool, bool), i64> = HashMap::new();
    let part2 = count_paths_with_required("svr", false, false, &graph, &mut memo2);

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
