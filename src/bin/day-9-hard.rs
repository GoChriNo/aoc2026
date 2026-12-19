use std::collections::{HashMap, HashSet};

use aoc::{self, Grid, read_input_for_day};

struct Edges<T> {
    data: Vec<T>,
    rows: usize,
    cols: usize,
    offset: usize,
}

impl<T: Default + Clone> Edges<T> {
    fn new_from_size(rows: usize, cols: usize) -> Self {
        let data_size = 2 * rows * cols + rows + cols;
        Self {
            data: vec![T::default(); data_size],
            rows: rows,
            cols: cols,
            offset: (rows + 1) * cols,
        }
    }

    // fn get_edges(&self, row: usize, col: usize) -> [&T; 4] {
    //     let top = &self.data[col + row * self.cols];
    //     let bot = &self.data[col + (row + 1) * self.cols];
    //     let left = &self.data[row + col * self.rows + self.offset];
    //     let right = &self.data[row + (col + 1) * self.rows + self.offset];

    //     return [top, right, bot, left];
    // }

    fn get_edges_mut(&mut self, row: usize, col: usize) -> [&mut T; 4] {
        let top = col + row * self.cols;
        let bot = col + (row + 1) * self.cols;
        let left = row + col * self.rows + self.offset;
        let right = row + (col + 1) * self.rows + self.offset;

        let out = self.data.get_disjoint_mut([top, right, bot, left]).unwrap();

        return out;
    }

    // fn top(&self, row: usize, col: usize) -> &T {
    //     return &self.data[col + row * self.cols];
    // }
    fn top_mut(&mut self, row: usize, col: usize) -> &mut T {
        return &mut self.data[col + row * self.cols];
    }

    // fn bot(&self, row: usize, col: usize) -> &T {
    //     return &self.data[col + (row + 1) * self.cols];
    // }
    fn bot_mut(&mut self, row: usize, col: usize) -> &mut T {
        return &mut self.data[col + (row + 1) * self.cols];
    }

    // fn left(&self, row: usize, col: usize) -> &T {
    //     return &self.data[row + col * self.rows + self.offset];
    // }
    fn left_mut(&mut self, row: usize, col: usize) -> &mut T {
        return &mut self.data[row + col * self.rows + self.offset];
    }

    // fn right(&self, row: usize, col: usize) -> &T {
    //     return &self.data[row + (col + 1) * self.rows + self.offset];
    // }
    fn right_mut(&mut self, row: usize, col: usize) -> &mut T {
        return &mut self.data[row + (col + 1) * self.rows + self.offset];
    }

    fn set_edges_to(&mut self, row: usize, col: usize, element: T) {
        for edge in self.get_edges_mut(row, col) {
            *edge = element.clone();
        }
    }
}

#[derive(Default, Clone, Copy, PartialEq, Debug)]
enum EdgeStatus {
    Yes,
    #[default]
    Maybe,
    No,
}

fn update_line(
    grid: &mut Grid<char>,
    sets: &mut HashMap<(usize, usize), usize>,
    row: usize,
    col: usize,
) -> Vec<(usize, usize)> {
    let set = *sets.get(&(row, col)).unwrap();
    let mut q: Vec<(usize, usize)> = Vec::new();
    q.push((row, col));

    let mut updated_points: Vec<(usize, usize)> = Vec::new();

    while q.len() != 0 {
        let (row, col) = q.pop().unwrap();
        let (row_i, col_i) = (row as i32, col as i32);
        let current_char = grid.get_u(row, col).unwrap();

        let matching: [usize; 2] = match current_char {
            '-' => [1, 3],
            '|' => [0, 2],
            'J' => [0, 3],
            '7' => [2, 3],
            'L' => [0, 1],
            'F' => [1, 2],
            _ => panic!(),
        };

        let directions = [
            (row_i - 1, col_i),
            (row_i, col_i + 1),
            (row_i + 1, col_i),
            (row_i, col_i - 1),
        ];
        for direction in matching {
            let (row, col) = directions[direction];
            if grid.get(row, col).is_none() {
                continue;
            }
            if sets.contains_key(&(row as usize, col as usize))
                && *sets.get(&(row as usize, col as usize)).unwrap() == set
            {
                continue;
            }
            if *grid.get_u(row as usize, col as usize).unwrap() == '#' {
                continue;
            }
            if *grid.get_u(row as usize, col as usize).unwrap() != '.' {
                q.push((row as usize, col as usize));
            } else {
                updated_points.push((row as usize, col as usize));
            }
            sets.insert((row as usize, col as usize), set);
        }
    }

    return updated_points;
}

fn match_direction(first: usize, second: usize) -> char {
    match [first, second] {
        [0, 1] | [1, 0] => 'L',
        [0, 2] | [2, 0] => '|',
        [0, 3] | [3, 0] => 'J',
        [1, 2] | [2, 1] => 'F',
        [1, 3] | [3, 1] => '-',
        [2, 3] | [3, 2] => '7',
        _ => panic!(),
    }
}

fn match_coord(index: usize, row: usize, col: usize) -> (usize, usize) {
    match index {
        0 => (row - 1, col),
        1 => (row, col + 1),
        2 => (row + 1, col),
        3 => (row, col - 1),
        _ => panic!(),
    }
}

fn solve_hard(contents: &str) {
    let mut grid = aoc::Grid::new_from_input(contents);
    let (rows, cols) = (grid.size.0 as usize, grid.size.1 as usize);

    let mut nodes = aoc::Grid::new_from_size(grid.size.0, grid.size.1, false);
    let mut edges: Edges<EdgeStatus> = Edges::new_from_size(grid.size.0 as usize, grid.size.1 as usize);
    let mut sets: HashMap<(usize, usize), usize> = HashMap::new();
    let mut set_id = 0;

    let mut positions: HashSet<(usize, usize)> = HashSet::new();
    let mut new_positions: HashSet<(usize, usize)> = HashSet::new();

    //init
    for row in 0..rows {
        for col in 0..cols {
            let c = *grid.get_u(row, col).unwrap();
            let (row, col) = (row as usize, col as usize);
            let valid_chars = ['|', '-', 'F', '7', 'L', 'J'];

            //edge edges are No
            if row == 0 {
                *edges.top_mut(row, col) = EdgeStatus::No;
            }
            if row + 1 == rows {
                *edges.bot_mut(row, col) = EdgeStatus::No;
            }
            if col == 0 {
                *edges.left_mut(row, col) = EdgeStatus::No;
            }
            if col + 1 == cols {
                *edges.right_mut(row, col) = EdgeStatus::No;
            }

            if c == '#' {
                edges.set_edges_to(row, col, EdgeStatus::No);
            }

            if valid_chars.contains(&c) {
                if !sets.contains_key(&(row, col)) {
                    sets.insert((row, col), set_id);
                    set_id += 1;
                    update_line(&mut grid, &mut sets, row, col);
                }

                let matching: [usize; 4] = match c {
                    '-' => [1, 3, 0, 2],
                    '|' => [0, 2, 1, 3],
                    'J' => [0, 3, 1, 2],
                    '7' => [2, 3, 0, 1],
                    'L' => [0, 1, 2, 3],
                    'F' => [1, 2, 0, 3],
                    _ => panic!(),
                };

                let edge_slice = edges.get_edges_mut(row, col);
                *edge_slice[matching[0]] = EdgeStatus::Yes;
                *edge_slice[matching[1]] = EdgeStatus::Yes;
                *edge_slice[matching[2]] = EdgeStatus::No;
                *edge_slice[matching[3]] = EdgeStatus::No;

                nodes.set_u(true, row, col);
            } else {
                positions.insert((row, col));
            }
        }
    }

    while positions.len() != 0 {
        for (row, col) in positions.iter() {
            let (row, col) = (*row, *col);

            let edge_slice = edges.get_edges_mut(row, col);

            let yes_edges: Vec<usize> = edge_slice
                .iter()
                .enumerate()
                .filter_map(|(i, e)| matches!(**e, EdgeStatus::Yes).then_some(i))
                .collect();
            let maybe_edges: Vec<usize> = edge_slice
                .iter()
                .enumerate()
                .filter_map(|(i, e)| matches!(**e, EdgeStatus::Maybe).then_some(i))
                .collect();

            if yes_edges.len() == 2 {
                //connect
                let symbol = match_direction(yes_edges[0], yes_edges[1]);
                let coords = match_coord(yes_edges[0], row, col);
                sets.insert((row, col), *sets.get(&coords).unwrap());
                grid.set_u(symbol, row, col);
                let updated_points = update_line(&mut grid, &mut sets, row, col);
                new_positions.extend(updated_points.iter());

                for e in maybe_edges {
                    *edge_slice[e] = EdgeStatus::No;
                    new_positions.insert(match_coord(e, row, col));
                }
            } else if yes_edges.len() == 1 && maybe_edges.len() == 1 {
                //connect
                let symbol = match_direction(yes_edges[0], maybe_edges[0]);
                let coords = match_coord(yes_edges[0], row, col);
                sets.insert((row, col), *sets.get(&coords).unwrap());
                grid.set_u(symbol, row, col);
                let updated_points = update_line(&mut grid, &mut sets, row, col);
                new_positions.extend(updated_points.iter());
                *edge_slice[maybe_edges[0]] = EdgeStatus::Yes;
                new_positions.insert(match_coord(maybe_edges[0], row, col));
            } else if yes_edges.len() == 0 && maybe_edges.len() == 2 {
                //connect
                let symbol = match_direction(maybe_edges[0], maybe_edges[1]);
                sets.insert((row, col), set_id);
                set_id += 1;
                grid.set_u(symbol, row, col);
                update_line(&mut grid, &mut sets, row, col);
                for e in maybe_edges {
                    *edge_slice[e] = EdgeStatus::Yes;
                    new_positions.insert(match_coord(e, row, col));
                }
            } else if yes_edges.len() == 1 {
                let coords = match_coord(yes_edges[0], row, col);
                sets.insert((row, col), *sets.get(&coords).unwrap());

                if maybe_edges.len() >= 2 {
                    //complex logic?
                    for e in maybe_edges {
                        let other = match_coord(e, row, col);
                        if sets.contains_key(&other) && sets.get(&other).unwrap() == sets.get(&(row, col)).unwrap() {
                            *edge_slice[e] = EdgeStatus::No;
                            new_positions.insert((row, col));
                            new_positions.insert(other);
                        }
                    }
                }
            }
        }

        positions.clear();
        positions.extend(std::mem::take(&mut new_positions));
    }

    //println!("{}", grid);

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
    let contents = read_input_for_day(9, false, false);
    solve_hard(&contents);
}
