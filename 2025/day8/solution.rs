use std::env;
use std::fs;

struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl UnionFind {
    fn new(n: usize) -> Self {
        UnionFind {
            parent: (0..n).collect(),
            size: vec![1; n],
        }
    }

    fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            self.parent[x] = self.find(self.parent[x]);
        }
        self.parent[x]
    }

    fn union(&mut self, x: usize, y: usize) {
        let px = self.find(x);
        let py = self.find(y);
        if px != py {
            if self.size[px] < self.size[py] {
                self.parent[px] = py;
                self.size[py] += self.size[px];
            } else {
                self.parent[py] = px;
                self.size[px] += self.size[py];
            }
        }
    }
}

fn solve(input: &str) -> (i64, i64) {
    let points: Vec<(i64, i64, i64)> = input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| {
            let nums: Vec<i64> = l.split(',').map(|n| n.parse().unwrap()).collect();
            (nums[0], nums[1], nums[2])
        })
        .collect();

    let n = points.len();
    let mut edges: Vec<(i64, usize, usize)> = Vec::new();

    for i in 0..n {
        for j in i + 1..n {
            let dx = points[i].0 - points[j].0;
            let dy = points[i].1 - points[j].1;
            let dz = points[i].2 - points[j].2;
            let dist_sq = dx * dx + dy * dy + dz * dz;
            edges.push((dist_sq, i, j));
        }
    }

    edges.sort_by_key(|e| e.0);

    let mut uf = UnionFind::new(n);

    for k in 0..1000.min(edges.len()) {
        let (_, i, j) = edges[k];
        uf.union(i, j);
    }

    let mut sizes: Vec<usize> = Vec::new();
    for i in 0..n {
        if uf.find(i) == i {
            sizes.push(uf.size[i]);
        }
    }

    sizes.sort();
    sizes.reverse();

    while sizes.len() < 3 {
        sizes.push(1);
    }

    let part1 = (sizes[0] as i64) * (sizes[1] as i64) * (sizes[2] as i64);

    let mut uf2 = UnionFind::new(n);
    let mut last_i = 0;
    let mut last_j = 0;

    for k in 0..edges.len() {
        let (_, i, j) = edges[k];
        if uf2.find(i) != uf2.find(j) {
            last_i = i;
            last_j = j;
            uf2.union(i, j);
            let root = uf2.find(i);
            if uf2.size[root] == n {
                break;
            }
        }
    }

    let part2 = points[last_i].0 * points[last_j].0;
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
