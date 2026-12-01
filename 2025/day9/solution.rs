use std::env;
use std::fs;
use std::collections::HashSet;

fn solve(input: &str) -> (i64, i64) {
    let points: Vec<(i64, i64)> = input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| {
            let nums: Vec<i64> = l.split(',').map(|n| n.parse().unwrap()).collect();
            (nums[0], nums[1])
        })
        .collect();

    let n = points.len();
    let mut max_area: i64 = 0;

    for i in 0..n {
        for j in i + 1..n {
            let dx = (points[i].0 - points[j].0).abs() + 1;
            let dy = (points[i].1 - points[j].1).abs() + 1;
            let area = dx * dy;
            if area > max_area {
                max_area = area;
            }
        }
    }

    let part1 = max_area;

    let mut edge_set: HashSet<(i64, i64)> = HashSet::new();
    for i in 0..n {
        let (x1, y1) = points[i];
        let (x2, y2) = points[(i + 1) % n];
        if x1 == x2 {
            let (ya, yb) = if y1 < y2 { (y1, y2) } else { (y2, y1) };
            for y in ya..=yb {
                edge_set.insert((x1, y));
            }
        } else {
            let (xa, xb) = if x1 < x2 { (x1, x2) } else { (x2, x1) };
            for x in xa..=xb {
                edge_set.insert((x, y1));
            }
        }
    }

    let min_x = edge_set.iter().map(|p| p.0).min().unwrap();
    let max_x = edge_set.iter().map(|p| p.0).max().unwrap();
    let min_y = edge_set.iter().map(|p| p.1).min().unwrap();
    let max_y = edge_set.iter().map(|p| p.1).max().unwrap();

    let mut h_edges: Vec<(i64, i64, i64)> = Vec::new();
    let mut v_edges: Vec<(i64, i64, i64)> = Vec::new();

    for i in 0..n {
        let (x1, y1) = points[i];
        let (x2, y2) = points[(i + 1) % n];
        if y1 == y2 {
            let (xa, xb) = if x1 < x2 { (x1, x2) } else { (x2, x1) };
            h_edges.push((y1, xa, xb));
        } else {
            let (ya, yb) = if y1 < y2 { (y1, y2) } else { (y2, y1) };
            v_edges.push((x1, ya, yb));
        }
    }

    let mut max_area2: i64 = 0;
    for i in 0..n {
        for j in i + 1..n {
            let (x1, y1) = points[i];
            let (x2, y2) = points[j];
            let (xa, xb) = if x1 < x2 { (x1, x2) } else { (x2, x1) };
            let (ya, yb) = if y1 < y2 { (y1, y2) } else { (y2, y1) };

            let mut valid = true;

            for &(hy, hxa, hxb) in &h_edges {
                if hy > ya && hy < yb {
                    if hxa < xb && hxb > xa {
                        valid = false;
                        break;
                    }
                }
            }

            if valid {
                for &(vx, vya, vyb) in &v_edges {
                    if vx > xa && vx < xb {
                        if vya < yb && vyb > ya {
                            valid = false;
                            break;
                        }
                    }
                }
            }

            if valid {
                let mid_x = (xa + xb) / 2;
                let mid_y = (ya + yb) / 2;
                let mut crossings = 0;
                for &(vx, vya, vyb) in &v_edges {
                    if vx > mid_x && mid_y >= vya && mid_y < vyb {
                        crossings += 1;
                    }
                }
                if crossings % 2 == 0 {
                    valid = false;
                }
            }

            if valid {
                let area = (xb - xa + 1) * (yb - ya + 1);
                if area > max_area2 {
                    max_area2 = area;
                }
            }
        }
    }

    let part2 = max_area2;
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
