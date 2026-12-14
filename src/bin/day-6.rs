use aoc;
use std::{
    collections::{HashMap, HashSet},
    fmt::Error,
};

// could use hashset instead of vec here?
fn init_graph(contents: &str) -> HashMap<i32, Vec<i32>> {
    let mut graph: HashMap<i32, Vec<i32>> = HashMap::new();
    for line in contents.lines() {
        let parts: Vec<&str> = line.split("-").collect();
        let current_node: i32 = parts[0].parse().unwrap();
        let other_nodes: Vec<&str> = parts[1].split(",").collect();

        for other_node in other_nodes {
            let graph_vec = graph.entry(current_node).or_default();
            let other_node_num: i32 = other_node.parse().unwrap();
            if !graph_vec.contains(&other_node_num) {
                graph_vec.push(other_node_num);
            }

            let graph_vec = graph.entry(other_node.parse().unwrap()).or_default();
            if !graph_vec.contains(&current_node) {
                graph_vec.push(current_node);
            }
        }
    }
    graph
}

fn solve_easy(contents: &str) -> (HashMap<i32, Vec<i32>>, i32) {
    let graph = init_graph(contents);

    let mut distance_to_nodes: Vec<HashSet<i32>> = Vec::new();
    distance_to_nodes.push(HashSet::new());

    //check which nodes are border
    for (node, neighbors) in &graph {
        if neighbors.len() < 4 {
            distance_to_nodes[0].insert(*node);
        }
    }

    let mut side_len: i32 = 0;

    loop {
        let mut next_nodes: HashSet<i32> = HashSet::new();
        for node in &distance_to_nodes[distance_to_nodes.len() - 1] {
            for neighbor in graph.get(node).unwrap() {
                if distance_to_nodes[distance_to_nodes.len() - 1].contains(neighbor) {
                    continue;
                }
                if distance_to_nodes.len() >= 2 && distance_to_nodes[distance_to_nodes.len() - 2].contains(neighbor) {
                    continue;
                }
                next_nodes.insert(*neighbor);
            }
        }
        if next_nodes.len() == 1 {
            println!("middle element: {}", next_nodes.iter().next().unwrap());
            distance_to_nodes.push(next_nodes);
            side_len = distance_to_nodes.len() as i32 * 2 - 1;
            break;
        }
        distance_to_nodes.push(next_nodes);
    }

    (graph, side_len)
}

// Be lucky to have the right orientation (cry)
fn solve_hard(graph: HashMap<i32, Vec<i32>>, side_len: i32) -> Result<(i32, i32), Error> {
    let mut node_coords: HashMap<i32, (i32, i32)> = HashMap::new();

    //find corner
    let mut starting_corner: i32 = 0;
    for (node, neighbors) in &graph {
        if neighbors.len() == 2 {
            starting_corner = *node;
            break;
        }
    }

    let mut already_done: HashSet<i32> = HashSet::new();
    let mut current_nodes: HashSet<i32> = HashSet::new();
    current_nodes.insert(starting_corner);
    node_coords.insert(starting_corner, (0, 0));

    loop {
        let mut current_neighbors: HashSet<i32> = HashSet::new();
        //collect all new nodes
        for node in &current_nodes {
            for neighbor in graph.get(node).unwrap() {
                if already_done.contains(neighbor) || current_nodes.contains(neighbor) {
                    continue;
                }
                current_neighbors.insert(*neighbor);
            }
        }

        if current_neighbors.len() == 0 {
            break;
        }

        if current_nodes.len() == 1 {
            assert!(current_neighbors.len() == 2);
            let mut it = current_neighbors.iter();
            let n1 = it.next().unwrap();
            let n2 = it.next().unwrap();

            node_coords.insert(*n1, (0, 1));
            node_coords.insert(*n2, (1, 0));
            already_done.extend(current_nodes.clone());
            current_nodes.clear();
            current_nodes.extend(current_neighbors);
            continue;
        }

        //add new nodes
        for new_node in &current_neighbors {
            let mut source_nodes: HashSet<i32> = HashSet::new();
            for neighbor in graph.get(&new_node).unwrap() {
                if current_nodes.contains(neighbor) {
                    source_nodes.insert(*neighbor);
                }
            }
            if source_nodes.len() == 1 {
                let source_node = source_nodes.iter().next().unwrap();
                if node_coords.get(source_node).unwrap().0 == 0 {
                    //down
                    let mut coords = *node_coords.get(source_node).unwrap();
                    coords.1 += 1;
                    node_coords.insert(*new_node, coords);
                } else if node_coords.get(source_node).unwrap().1 == 0 {
                    //right
                    let mut coords = *node_coords.get(source_node).unwrap();
                    coords.0 += 1;
                    node_coords.insert(*new_node, coords);
                }
            } else if source_nodes.len() == 2 {
                let mut it = source_nodes.iter();
                let s1 = it.next().unwrap();
                let s2 = it.next().unwrap();
                let s1_coords = *node_coords.get(s1).unwrap();
                let s2_coords = *node_coords.get(s2).unwrap();
                node_coords.insert(*new_node, (s1_coords.0.max(s2_coords.0), s1_coords.1.max(s2_coords.1)));
            }
        }

        already_done.extend(current_nodes.clone());
        current_nodes.clear();
        current_nodes.extend(current_neighbors);
    }

    let t_x = 47 - node_coords.get(&1).unwrap().0;
    let t_y = 30 - node_coords.get(&1).unwrap().1;

    let og_2_x = node_coords.get(&2).unwrap().0;
    let og_2_y = node_coords.get(&2).unwrap().1;

    let og_2026_x = node_coords.get(&2026).unwrap().0;
    let og_2026_y = node_coords.get(&2026).unwrap().1;

    let current_2_x = og_2_x + t_x;
    let current_2_y = og_2_y + t_y;

    let current_2026_x = og_2026_x + t_x;
    let current_2026_y = og_2026_y + t_y;

    if current_2_x == 29 && current_2_y == 59 {
        return Ok((current_2026_x, current_2026_y));
    } else {
        return Err(Error);
    }
}

fn main() {
    let contents = aoc::read_input_for_day(6, false, false);
    loop {
        let (graph, side_len) = solve_easy(&contents);
        let x = solve_hard(graph, side_len);
        if !x.is_err() {
            println!("hard result: {},{}", x.unwrap().0, x.unwrap().1);
            break;
        }
    }
}
