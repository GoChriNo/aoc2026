use std::collections::{HashMap, VecDeque};

use aoc::{self, Grid, read_input_for_day};

fn solve_lab(lines: &str) -> i16 {
    let grid = Grid::new_from_input(lines);

    let mut edges: Grid<[(i16, i16); 4]> = Grid::new_from_size(grid.size.0, grid.size.1, [(0, 0); 4]);
    let mut robots: Vec<(i16, i16)> = Vec::new();
    let mut shelter: Vec<(i16, i16)> = Vec::new();

    let valid_chars = ['.', '@', 'S'];
    let mut num = 0;

    for (c, row, col) in grid.iter() {
        let (row, col) = (row as i16, col as i16);
        if valid_chars.contains(c) {
            num += 1;
            for (i, (dr, dc)) in [(-1, 0), (0, 1), (1, 0), (0, -1)].iter().enumerate() {
                let other = grid.get((row + dr) as i32, (col + dc) as i32);
                if !other.is_none() && ['.', '@', 'S'].contains(other.unwrap()) {
                    edges.get_mut(row as i32, col as i32).unwrap()[i] = (row + dr, col + dc);
                }
            }
        }
        match *c {
            '@' => robots.push((row, col)),
            'S' => shelter.push((row, col)),
            _ => {}
        };
    }

    // let mut distances: HashMap<(i16, i16), i16> = HashMap::new();

    // for robot in robots.iter() {
    //     let mut q: Vec<(i16, i16)> = Vec::new();
    //     q.insert(0, *robot);

    //     distances.insert(*robot, 0);

    //     while q.len() != 0 {
    //         let node = q.pop().unwrap();
    //         for other in edges.get(&node).unwrap() {
    //             if *other == (0, 0) {continue;}
    //             if distances.contains_key(other) {continue;}
    //             q.insert(0, *other);
    //             distances.insert(*other, *distances.get(&node).unwrap() + 1);
    //         }
    //     }

    // }

    let mut q: VecDeque<Vec<(i16, i16)>> = VecDeque::new();
    q.push_back(robots.clone());

    let mut seen: HashMap<Vec<(i16, i16)>, i16> = HashMap::new();
    seen.insert(robots.clone(), 0);

    let expected_num: i128 = (num / robots.len() as i128).pow(robots.len() as u32);
    let total: i128 = 100;

    while q.len() != 0 {
        if seen.len() % 10000 == 0 {
            let a = total * seen.len() as i128 / expected_num;
            let b = total - a;
            print!(
                "\r[{}{}] {:3}% - {}/{}",
                "#".repeat(a as usize),
                "-".repeat(b as usize),
                100 * seen.len() as i128 / expected_num,
                seen.len(),
                expected_num
            );
        }

        let rs = q.pop_front().unwrap();
        for d in 0..4 {
            let mut valid: bool = false;
            let mut new_positions: Vec<(i16, i16)> = Vec::new();
            for r in rs.iter() {
                let other = edges.get(r.0 as i32, r.1 as i32).unwrap()[d];
                if other == (0, 0) {
                    new_positions.push(*r);
                } else {
                    valid = true;
                    new_positions.push(other);
                }
            }

            if valid {
                if seen.contains_key(&new_positions) {
                    continue;
                }
                if shelter == new_positions {
                    return seen.get(&rs).unwrap() + 1;
                }
                let distance = seen.get(&rs).unwrap() + 1;
                q.push_back(new_positions.clone());
                seen.insert(new_positions, distance);
            }
        }
    }

    panic!();
}

fn solve_easy(contents: &str) {
    let labs = contents.split("\n\n");
    let mut instruction_product: i64 = 1;
    for lab in labs {
        println!("start");
        instruction_product *= solve_lab(lab) as i64;
    }
    println!("Reult: {instruction_product}");
}

fn main() {
    let contents = read_input_for_day(10, false, false);
    solve_easy(&contents);
}
