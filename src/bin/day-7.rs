use std::collections::HashMap;

use aoc;

fn parse_coords(coords: &str) -> (i32, i32) {
    let mut iter = coords.split(",");
    let n1: i32 = iter.next().unwrap().to_string().parse().unwrap();
    let n2: i32 = iter.next().unwrap().to_string().parse().unwrap();
    (n1, n2)
}

fn build_dag(contents: &str) -> (HashMap<&str, (i32, i32)>, HashMap<&str, (&str, &str)>) {
    let mut positions: HashMap<&str, (i32, i32)> = HashMap::new();
    let mut dependencies: HashMap<&str, (&str, &str)> = HashMap::new();

    for line in contents.lines() {
        let mut parts_iter = line.split_whitespace();
        let key = parts_iter.next().unwrap();

        //"is"
        parts_iter.next();

        //check
        let current = parts_iter.next().unwrap();

        if current == "at" {
            let (x, y) = parse_coords(parts_iter.next().unwrap());
            positions.entry(key).insert_entry((x, y));
        } else if current == "between" {
            let key2 = parts_iter.next().unwrap();

            // and
            parts_iter.next();

            let key3 = parts_iter.next().unwrap();

            dependencies.entry(key).insert_entry((key2, key3));
        } else {
            let (x, y) = parse_coords(current);

            //from
            parts_iter.next();

            let key2 = parts_iter.next().unwrap();

            dependencies.entry(key).insert_entry((key2, key2));
            positions.entry(key).insert_entry((x, y));
        }
    }

    return (positions, dependencies);
}

fn build_dependency_graph<'a>(dependencies: &'a HashMap<&str, (&str, &str)>) -> Vec<&'a str> {
    let mut d_graph: Vec<&str> = Vec::new();

    let mut stack: Vec<&str> = vec!["SHOVEL"];
    while stack.len() > 0 {
        let current_element = stack[stack.len() - 1];

        // no dependencies
        if !dependencies.contains_key(current_element) {
            d_graph.push(stack.pop().unwrap());
        } else {
            let (d1, d2) = dependencies.get(current_element).unwrap();

            // one dependency
            if d1 == d2 {
                if !d_graph.contains(d1) {
                    stack.push(d1);
                } else {
                    d_graph.push(stack.pop().unwrap());
                }

            // two dependencies
            } else {
                // only append one node max to have a depth first search
                if !d_graph.contains(d1) {
                    stack.push(d1);
                } else if !d_graph.contains(d2) {
                    stack.push(d2);
                } else {
                    d_graph.push(stack.pop().unwrap());
                }
            }
        }
    }

    d_graph
}

fn solve_easy(contents: &str) {
    let (mut positions, dependencies) = build_dag(contents);

    let d_graph = build_dependency_graph(&dependencies);

    for node in d_graph {
        if !dependencies.contains_key(node) {
            continue;
        }

        let (d1, d2) = dependencies.get(node).unwrap();
        if d1 == d2 {
            let (x, y) = *positions.get(d1).unwrap();
            let (dx, dy) = *positions.get(node).unwrap();

            positions.entry(node).insert_entry((x + dx, y + dy));
        } else {
            let (x1, y1) = *positions.get(d1).unwrap();
            let (x2, y2) = *positions.get(d2).unwrap();

            let (dx, dy) = (x2 - x1, y2 - y1);
            let (x, y) = (x1 as f64 + (0.5 * dx as f64), y1 as f64 + (0.5 * dy as f64));
            positions.entry(node).insert_entry((x as i32, y as i32));
        }
    }

    let (shovel_x, shovel_y) = positions.get("SHOVEL").unwrap();
    println!("SHOVEL position: ({}, {})", shovel_x, shovel_y);
}

fn main() {
    let contents = aoc::read_input_for_day(7, false, false);
    solve_easy(&contents);
}
