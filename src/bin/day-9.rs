use std::collections::{HashMap, HashSet};

use aoc::{Grid, read_input_for_day};

#[derive(PartialEq, Clone, Copy)]
enum ConnectionType {
    Yes,
    Maybe,
    No,
}

fn solve_grid(contents: &str) -> Grid<char> {
    let mut grid: Grid<char> = Grid::new_from_input(contents);

    let (rows, cols) = grid.size;

    let mut positions: HashSet<(i32, i32)> = HashSet::new();
    let mut new_positions: HashSet<(i32, i32)> = HashSet::new();

    for row in 0..rows {
        for col in 0..cols {
            positions.insert((row, col));
        }
    }

    while positions.len() != 0 {
        for (row, col) in &positions {
            let (row, col) = (*row, *col);
            if grid.get(row, col).unwrap() != &'.' {
                continue;
            }

            let mut connection_values: Vec<Option<char>> = Vec::new();
            let mut connection_coords: Vec<(i32, i32)> = Vec::new();
            let mut connection_types: Vec<ConnectionType> = Vec::new();

            connection_coords.push((row - 1, col));
            connection_coords.push((row, col - 1));
            connection_coords.push((row, col + 1));
            connection_coords.push((row + 1, col));

            for (r, c) in &connection_coords {
                connection_values.push(grid.get(*r, *c).copied());
            }

            let accepted_connections: [[char; 3]; 4] =
                [['F', '7', '|'], ['F', 'L', '-'], ['J', '7', '-'], ['L', 'J', '|']];

            for (i, val) in connection_values.iter().enumerate() {
                if val.is_none() || val.unwrap() == '#' {
                    connection_types.push(ConnectionType::No);
                } else if val.unwrap() == '.' {
                    connection_types.push(ConnectionType::Maybe);
                } else if accepted_connections[i].contains(&val.unwrap()) {
                    connection_types.push(ConnectionType::Yes);
                } else {
                    connection_types.push(ConnectionType::No);
                }
            }

            let yes_indices: Vec<usize> = connection_types
                .iter()
                .enumerate()
                .filter(|(_, x)| *x == &ConnectionType::Yes)
                .map(|(i, _)| i)
                .collect();
            let maybe_indices: Vec<usize> = connection_types
                .iter()
                .enumerate()
                .filter(|(_, x)| *x == &ConnectionType::Maybe)
                .map(|(i, _)| i)
                .collect();
            let no_indices: Vec<usize> = connection_types
                .iter()
                .enumerate()
                .filter(|(_, x)| *x == &ConnectionType::No)
                .map(|(i, _)| i)
                .collect();

            let num_yes = yes_indices.len();
            let num_maybe = maybe_indices.len();
            let num_no = no_indices.len();

            if num_no >= 3 {
                continue;
            }
            if num_yes > 2 {
                panic!("broke")
            }

            let mut assignment: HashMap<(usize, usize), char> = HashMap::new();
            assignment.insert((0, 1), 'J');
            assignment.insert((0, 2), 'L');
            assignment.insert((0, 3), '|');
            assignment.insert((1, 2), '-');
            assignment.insert((1, 3), '7');
            assignment.insert((2, 3), 'F');

            let mut changed = true;
            if num_yes == 2 {
                grid.set(*assignment.get(&(yes_indices[0], yes_indices[1])).unwrap(), row, col);
            } else if num_yes == 1 && num_maybe == 1 {
                let mut a = yes_indices[0];
                let mut b = maybe_indices[0];
                if b < a {
                    (a, b) = (b, a);
                }
                grid.set(*assignment.get(&(a, b)).unwrap(), row, col);
            } else if num_maybe == 2 && num_yes == 0 {
                grid.set(
                    *assignment.get(&(maybe_indices[0], maybe_indices[1])).unwrap(),
                    row,
                    col,
                );
            } else {
                changed = false;
            }

            if changed {
                for i in 0..4 {
                    if !connection_values[i].is_none() && connection_values[i].unwrap() == '.' {
                        new_positions.insert(connection_coords[i]);
                    }
                }
            }
        }

        positions.clear();
        positions.extend(std::mem::take(&mut new_positions));
    }

    return grid;
}

fn solve_easy(contents: &str) {
    let grid = solve_grid(contents);

    let mut point_assignment: HashMap<char, i32> = HashMap::new();
    point_assignment.insert('|', 2);
    point_assignment.insert('-', 3);
    point_assignment.insert('F', 5);
    point_assignment.insert('7', 7);
    point_assignment.insert('L', 11);
    point_assignment.insert('J', 13);

    let valid_chars = ['|', '-', 'F', '7', 'L', 'J'];

    let mut ms: i64 = 0;

    for (c, row, col) in grid.iter() {
        if valid_chars.contains(c) {
            ms += (1 + row + col * 1000) as i64 * *point_assignment.get(c).unwrap() as i64;
        }
    }

    println!("Microseconds needed: {ms}");
}

fn main() {
    let contents: String = read_input_for_day(9, false, false);
    solve_easy(&contents);
}
