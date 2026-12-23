use std::collections::{HashMap, HashSet};

use aoc::{self, Grid, read_input_for_day};

fn solve_lab(lines: &str) -> i32 {
    let mut nodes: Vec<(i32, i32)> = Vec::new();
    let mut edges: HashMap<(i32, i32), Vec<(i32, i32)>> = HashMap::new();
    let mut robots: HashSet<(i32, i32)> = HashSet::new();
    let mut shelter: HashSet<(i32, i32)> = HashSet::new();

    let grid = Grid::new_from_input(lines);

    let valid_chars = ['.', '@', 'S'];

    for (c, row, col) in grid.iter() {
        if valid_chars.contains(c) {
            for (dr, dc) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                let other = grid.get(row + dr, col + dc);
                if !other.is_none() && ['.', '@', 'S'].contains(other.unwrap()) {
                    nodes.push((row + dr, col + dr));
                    edges.entry((row, col)).or_default().push((row + dr, col + dc));
                }
            }
        }
        match *c {
            '@' => robots.insert((row, col)),
            'S' => shelter.insert((row, col)),
            _ => false,
        };
    }

    let mut instruction_sum = 0;

    //bfs
    for robot in robots.iter() {
        let mut q: Vec<(i32, i32)> = Vec::new();
        q.insert(0, *robot);

        let mut seen: HashMap<(i32, i32), i32> = HashMap::new();
        seen.insert(*robot, 0);

        'w: while q.len() != 0 {
            let node = q.pop().unwrap();
            for other in edges.get(&node).unwrap() {
                if seen.contains_key(other) {
                    continue;
                }
                if shelter.contains(other) {
                    instruction_sum += *seen.get(&node).unwrap() + 1;
                    break 'w;
                }
                q.insert(0, *other);
                seen.insert(*other, *seen.get(&node).unwrap() + 1);
            }
        }
    }
    println!("robots: {}", robots.len());
    println!("valid fields: {}", edges.len());
    instruction_sum
}

fn solve_easy(contents: &str) {
    let labs = contents.split("\n\n");
    let mut instruction_product: i64 = 1;
    for lab in labs {
        instruction_product *= solve_lab(lab) as i64;
    }
    println!("Reult: {instruction_product}");
}

fn main() {
    let contents = read_input_for_day(10, false, false);
    solve_easy(&contents);
}
