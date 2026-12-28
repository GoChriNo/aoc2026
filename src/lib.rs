pub mod grid;
pub use grid::Grid;

pub mod uf;
pub use uf::UnionFind;

pub mod point;
pub use point::Point2D;

pub mod linear;

pub mod graph;
pub use graph::SimpleGraph;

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
