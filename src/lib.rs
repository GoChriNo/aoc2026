use std::fs;

pub fn read_input_for_day(day: i8, hard: bool, example: bool) -> String {
    assert!(day > 0 && day <= 12);

    let file_name: &str;
    if example {
        file_name = "example";
    } else if hard {
        file_name = "hard"
    } else {
        file_name = "easy"
    }


    let file_path: String = format!("inputs/day-{}/{}.txt", day, file_name);

    let contents = fs::read_to_string(file_path).expect("File not found.");

    contents

}



pub struct Grid<T> {
    grid: Vec<Vec<T>>,
    pub size: (i32, i32),
}

pub struct GridIterator<'a, T> {
    grid: &'a Grid<T>,
    pos: (i32, i32),
    filter_on: Option<T>,
}



impl<T> Grid<T> {
    pub fn new() -> Self {
        Self {grid: vec![], size: (0,0)}
    }

    pub fn add_row(&mut self, row: Vec<T>) {
        
        if self.size == (0,0) {
            self.size = (0,row.len() as i32);
        }
        
        if row.len() as i32 != self.size.1 {
            panic!("Row has not the correct size!");
        }

        self.grid.push(row);
        self.size.0 += 1;
    }


    pub fn iter(&self) -> GridIterator<'_, T> {
        GridIterator {grid: &self, pos: (0, 0), filter_on: None}
    }

    pub fn iter_on(&self, element: T) -> GridIterator<'_, T> {
        GridIterator {grid: &self, pos: (0, 0), filter_on: Some(element)}
    }

    pub fn get(&self, y: i32, x: i32) -> Option<&T> {
        if x < 0 || x >= self.size.0 as i32 {
            return None;
        }
        if y < 0 || y >= self.size.1 as i32 {
            return None;
        }
        Some(&self.grid[y as usize][x as usize])
    }
}


impl Grid<char> {
    pub fn new_from_input(input: &str) -> Grid<char> {
        let mut new_grid: Grid<char> = Grid::new();
        for line in input.lines() {
            new_grid.add_row(line.chars().collect());
        }
        return new_grid;

    }
}

impl<'a, T: PartialEq> Iterator for GridIterator<'a, T> {
    type Item = (&'a T, i32, i32);

    fn next(&mut self) -> Option<Self::Item> {
        
        let mut current_value: &T;
        let mut current_pos: (i32, i32);

        loop {
            if self.pos.0 >= self.grid.size.0 {
                return None;
            }

            current_value = &self.grid.grid[self.pos.0 as usize][self.pos.1 as usize];
            current_pos = self.pos;
            
            
            self.pos.1 += 1;
            if self.pos.1 >= self.grid.size.1 {
                self.pos.0 += 1;
                self.pos.1 = 0;
            };
            
            if self.filter_on.is_none() || self.filter_on.as_ref() == Some(current_value) {
                break;
            }

        }


        return Some((current_value, current_pos.0, current_pos.1));
    }
}