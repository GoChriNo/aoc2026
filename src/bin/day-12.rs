use std::collections::VecDeque;

use aoc::{self, Grid, Point2D, SimpleGraph, read_input_for_day};

const DIRECTIONS: [Point2D<i32>; 4] = [
    Point2D { x: 0, y: 1 },
    Point2D { x: 0, y: -1 },
    Point2D { x: 1, y: 0 },
    Point2D { x: -1, y: 0 },
];

fn parse_input(contents: &str) -> (Vec<char>, Vec<Grid<char>>, Vec<Grid<char>>) {
    let mut room_names: Vec<char> = Vec::new();
    let mut recursive_grids: Vec<Grid<char>> = Vec::new();
    let mut mundane_grids: Vec<Grid<char>> = Vec::new();

    let it = contents.split("\n\n\n");

    for room_content in it {
        let mut p_it = room_content.split("\n\n");
        room_names.push(p_it.next().unwrap().chars().collect::<Vec<char>>()[6]);
        recursive_grids.push(Grid::new_from_input(p_it.next().unwrap()));
        mundane_grids.push(Grid::new_from_input(p_it.next().unwrap()));
    }

    return (room_names, recursive_grids, mundane_grids);
}

fn simple_bfs(grid: &Grid<char>, source: Point2D<i32>) -> Grid<i32> {
    let mut seen: Grid<i32> = Grid::new_from_size(grid.size.0, grid.size.1, -1);

    seen.set(0, source.y, source.x);

    let mut q: VecDeque<Point2D<i32>> = VecDeque::new();
    q.push_back(source);

    while q.len() != 0 {
        let current = q.pop_front().unwrap();

        for d in DIRECTIONS {
            let neighbor_point = current + d;
            let neighbor = grid.get_p32(neighbor_point);
            if neighbor.is_none() {
                continue;
            }
            if neighbor.unwrap() == &'#' {
                continue;
            }
            if *seen.get_p32(neighbor_point).unwrap() != -1 {
                continue;
            }

            q.push_back(neighbor_point);
            seen.set_p32(seen.get_p32(current).unwrap() + 1, neighbor_point);
        }
    }

    seen
}

fn generate_graph(grid: &Grid<usize>, recursive_distances: &Grid<[i64; 6]>, layer: usize) -> SimpleGraph {
    let n = grid.size.0;
    let mut graph = SimpleGraph::new((2 * n + 2 * n * n) as usize);

    let offset = (n + 1) * n;
    for (num, row, col) in grid.iter() {
        let current_distances = recursive_distances.get_u(layer, *num).unwrap();
        let top = (row * n) + col;
        let bot = ((row + 1) * n) + col;
        let left = row * (n + 1) + col + offset;
        let right = row * (n + 1) + col + 1 + offset;

        if current_distances[0] >= 0 {
            graph.add_edge(left as usize, top as usize, current_distances[0] as u64);
            graph.add_edge(top as usize, left as usize, current_distances[0] as u64);
        }
        if current_distances[1] >= 0 {
            graph.add_edge(left as usize, right as usize, current_distances[1] as u64);
            graph.add_edge(right as usize, left as usize, current_distances[1] as u64);
        }
        if current_distances[2] >= 0 {
            graph.add_edge(left as usize, bot as usize, current_distances[2] as u64);
            graph.add_edge(bot as usize, left as usize, current_distances[2] as u64);
        }
        if current_distances[3] >= 0 {
            graph.add_edge(top as usize, right as usize, current_distances[3] as u64);
            graph.add_edge(right as usize, top as usize, current_distances[3] as u64);
        }
        if current_distances[4] >= 0 {
            graph.add_edge(top as usize, bot as usize, current_distances[4] as u64);
            graph.add_edge(bot as usize, top as usize, current_distances[4] as u64);
        }
        if current_distances[5] >= 0 {
            graph.add_edge(right as usize, bot as usize, current_distances[5] as u64);
            graph.add_edge(bot as usize, right as usize, current_distances[5] as u64);
        }
    }

    graph
}

fn solve_mundane_grid(grid: &Grid<char>) -> [i64; 6] {
    let n = grid.size.0;
    let target_points = [
        Point2D::from(0, (n - 1) / 2),     //left
        Point2D::from((n - 1) / 2, 0),     //top
        Point2D::from(n - 1, (n - 1) / 2), //right
        Point2D::from((n - 1) / 2, n - 1), //bot
    ];

    let mut output: [i64; 6] = [-1; 6];
    let mut curr = 0;

    for i in 0..4 {
        let distances = simple_bfs(&grid, target_points[i]);
        for j in (i + 1)..4 {
            if *distances.get_p32(target_points[j]).unwrap() != -1 {
                output[curr] = (*distances.get_p32(target_points[j]).unwrap() + 1) as i64;
            }
            curr += 1;
        }
    }
    output
}

fn solve_recursive_grid(grid: &Grid<usize>, recursive_distances: &Grid<[i64; 6]>, layer: usize) -> [i64; 6] {
    let graph = generate_graph(grid, recursive_distances, layer);
    let n = grid.size.0;

    let offset = (n + 1) * n;
    let middle_index = (n - 1) / 2;

    let left = (middle_index * (n + 1) + offset) as usize;
    let top = middle_index as usize;
    let right = (offset + (middle_index * (n + 1)) + n) as usize;
    let bot = (middle_index + n * n) as usize;

    let target_points = [left, top, right, bot];
    let mut output = [-1; 6];
    let mut curr = 0;

    for i in 0..4 {
        let distances = graph.shortest_paths(target_points[i]);
        for j in (i + 1)..4 {
            if distances[target_points[j]] < u64::MAX {
                output[curr] = distances[target_points[j]] as i64;
            }
            curr += 1;
        }
    }
    output
}

fn transform_recusive_grids(recursive_grids: &Vec<Grid<char>>, room_names: &Vec<char>) -> Vec<Grid<usize>> {
    let n = recursive_grids.iter().next().unwrap().size.0;
    let mut new_recursive_grids: Vec<Grid<usize>> = Vec::new();
    for rgrid in recursive_grids.iter() {
        let mut new_grid: Grid<usize> = Grid::new_from_size(n, n, 0);
        for (c, row, col) in rgrid.iter() {
            new_grid.set(room_names.iter().position(|x| x == c).unwrap(), row, col);
        }
        new_recursive_grids.push(new_grid);
    }

    new_recursive_grids
}

fn solve_easy(contents: &str) {
    let (room_names, recursive_grids, mundande_grids) = parse_input(contents);
    let recursive_grids = transform_recusive_grids(&recursive_grids, &room_names);

    let mut recursive_distances: Grid<[i64; 6]> = Grid::new_from_size(9, room_names.len() as i32, [-1; 6]);

    for i in 0..room_names.len() {
        recursive_distances.set_u(solve_mundane_grid(&mundande_grids[i]), 0, i);
    }

    for i in 0..room_names.len() {
        solve_recursive_grid(&recursive_grids[i], &recursive_distances, 0);
    }

    for l in 0..8 {
        for i in 0..room_names.len() {
            let new_distances = solve_recursive_grid(&recursive_grids[i], &recursive_distances, l);
            recursive_distances.set_u(new_distances, l + 1, i);
        }
    }

    let t_index = room_names.iter().position(|&x| x == 'T').unwrap();
    let final_distances = solve_recursive_grid(&recursive_grids[t_index], &recursive_distances, 8);

    println!("final distance: {}", final_distances[1] - 1);
}

fn main() {
    let contents = read_input_for_day(12, false, false);
    solve_easy(&contents);
}
