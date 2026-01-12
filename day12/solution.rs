use std::env;
use std::fs;
use std::collections::HashSet;

type Shape = Vec<(i32, i32)>;

fn parse_shape(lines: &[&str]) -> Shape {
    let mut cells = Vec::new();
    for (r, line) in lines.iter().enumerate() {
        for (c, ch) in line.chars().enumerate() {
            if ch == '#' {
                cells.push((r as i32, c as i32));
            }
        }
    }
    normalize(&cells)
}

fn normalize(cells: &[(i32, i32)]) -> Shape {
    if cells.is_empty() {
        return Vec::new();
    }
    let min_r = cells.iter().map(|c| c.0).min().unwrap();
    let min_c = cells.iter().map(|c| c.1).min().unwrap();
    let mut result: Vec<(i32, i32)> = cells.iter().map(|c| (c.0 - min_r, c.1 - min_c)).collect();
    result.sort();
    result
}

fn rotate90(cells: &[(i32, i32)]) -> Shape {
    normalize(&cells.iter().map(|&(r, c)| (c, -r)).collect::<Vec<_>>())
}

fn flip_h(cells: &[(i32, i32)]) -> Shape {
    normalize(&cells.iter().map(|&(r, c)| (r, -c)).collect::<Vec<_>>())
}

fn all_orientations(shape: &Shape) -> Vec<Shape> {
    let mut seen: HashSet<Shape> = HashSet::new();
    let mut result = Vec::new();

    let mut current = shape.clone();
    for _ in 0..4 {
        if seen.insert(current.clone()) {
            result.push(current.clone());
        }
        let flipped = flip_h(&current);
        if seen.insert(flipped.clone()) {
            result.push(flipped);
        }
        current = rotate90(&current);
    }
    result
}

fn can_place(grid: &[Vec<bool>], shape: &Shape, r: i32, c: i32, height: i32, width: i32) -> bool {
    for &(dr, dc) in shape {
        let nr = r + dr;
        let nc = c + dc;
        if nr < 0 || nr >= height || nc < 0 || nc >= width {
            return false;
        }
        if grid[nr as usize][nc as usize] {
            return false;
        }
    }
    true
}

fn place(grid: &mut [Vec<bool>], shape: &Shape, r: i32, c: i32) {
    for &(dr, dc) in shape {
        grid[(r + dr) as usize][(c + dc) as usize] = true;
    }
}

fn unplace(grid: &mut [Vec<bool>], shape: &Shape, r: i32, c: i32) {
    for &(dr, dc) in shape {
        grid[(r + dr) as usize][(c + dc) as usize] = false;
    }
}

fn solve(
    grid: &mut Vec<Vec<bool>>,
    pieces: &mut Vec<usize>,
    all_shapes: &[Vec<Shape>],
    height: i32,
    width: i32,
) -> bool {
    // Find first piece type that still needs to be placed
    let mut piece_idx = None;
    for (i, &count) in pieces.iter().enumerate() {
        if count > 0 {
            piece_idx = Some(i);
            break;
        }
    }

    // All pieces placed - success!
    if piece_idx.is_none() {
        return true;
    }

    let shape_idx = piece_idx.unwrap();

    // Try all positions and orientations for this piece
    for r in 0..height {
        for c in 0..width {
            for orientation in &all_shapes[shape_idx] {
                if can_place(grid, orientation, r, c, height, width) {
                    place(grid, orientation, r, c);
                    pieces[shape_idx] -= 1;

                    if solve(grid, pieces, all_shapes, height, width) {
                        return true;
                    }

                    pieces[shape_idx] += 1;
                    unplace(grid, orientation, r, c);
                }
            }
        }
    }

    false
}

fn can_fit_region(width: i32, height: i32, counts: &[usize], all_shapes: &[Vec<Shape>], base_shapes: &[Shape]) -> bool {
    let total_cells: usize = counts.iter().zip(base_shapes.iter())
        .map(|(&count, shape)| count * shape.len())
        .sum();

    if total_cells > (width * height) as usize {
        return false;
    }

    let mut grid = vec![vec![false; width as usize]; height as usize];
    let mut pieces = counts.to_vec();

    solve(&mut grid, &mut pieces, all_shapes, height, width)
}

fn solve_puzzle(input: &str) -> (i64, i64) {
    let lines: Vec<&str> = input.lines().collect();

    let mut base_shapes: Vec<Shape> = Vec::new();
    let mut all_shapes: Vec<Vec<Shape>> = Vec::new();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i].trim();
        if line.is_empty() {
            i += 1;
            continue;
        }

        if line.contains(':') && !line.contains('x') {
            let mut shape_lines = Vec::new();
            i += 1;
            while i < lines.len() && !lines[i].trim().is_empty() && !lines[i].contains(':') {
                shape_lines.push(lines[i]);
                i += 1;
            }
            let shape = parse_shape(&shape_lines);
            let orientations = all_orientations(&shape);
            base_shapes.push(shape);
            all_shapes.push(orientations);
        } else {
            break;
        }
    }

    let mut regions: Vec<(i32, i32, Vec<usize>)> = Vec::new();

    while i < lines.len() {
        let line = lines[i].trim();
        if line.is_empty() {
            i += 1;
            continue;
        }

        if line.contains('x') && line.contains(':') {
            let parts: Vec<&str> = line.split(':').collect();
            let dims: Vec<i32> = parts[0].trim().split('x')
                .map(|s| s.parse().unwrap())
                .collect();
            let counts: Vec<usize> = parts[1].trim().split_whitespace()
                .map(|s| s.parse().unwrap())
                .collect();
            regions.push((dims[0], dims[1], counts));
        }
        i += 1;
    }

    let mut count = 0i64;
    for (width, height, counts) in &regions {
        if can_fit_region(*width, *height, counts, &all_shapes, &base_shapes) {
            count += 1;
        }
    }

    (count, 0)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <input_file>", args[0]);
        std::process::exit(1);
    }

    let input = fs::read_to_string(&args[1]).expect("Failed to read input file");

    let (part1, part2) = solve_puzzle(&input);
    println!("{}", part1);
    println!("{}", part2);
}
