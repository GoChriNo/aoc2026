use aoc::read_input_for_day;
use std::cmp::Ordering;

#[derive(PartialEq, Eq, Clone, Copy)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    fn from_char(c: char) -> Self {
        match c {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            _ => panic!("Not a valid char!"),
        }
    }
}

impl PartialOrd for Color {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(&other))
    }
}

impl Ord for Color {
    fn cmp(&self, other: &Self) -> Ordering {
        let order = [
            Color::Red,
            Color::Violet,
            Color::Blue,
            Color::Green,
            Color::Yellow,
            Color::Orange,
        ];
        order
            .iter()
            .position(|x| x == self)
            .unwrap()
            .cmp(&order.iter().position(|x| x == other).unwrap())
    }
}

struct Robot {
    current_color: Color,
    distance_traveled: u32,
    color_order: [Color; 6],
}

impl Robot {
    fn new() -> Self {
        Self {
            current_color: Color::Red,
            distance_traveled: 0,
            color_order: [
                Color::Red,
                Color::Orange,
                Color::Yellow,
                Color::Green,
                Color::Blue,
                Color::Violet,
            ],
        }
    }

    fn move_to(&mut self, color: Color) {
        let current_position = self.color_order.iter().position(|&x| x == self.current_color).unwrap();
        let target_position = self.color_order.iter().position(|&x| x == color).unwrap();

        if current_position == target_position {
            self.distance_traveled += 6;
        } else if current_position < target_position {
            self.distance_traveled += (target_position - current_position) as u32;
        } else {
            self.distance_traveled += (target_position + 6 - current_position) as u32;
        }

        self.current_color = color;
    }
}

fn solve_easy(colors: &String) {
    let mut r = Robot::new();

    for c in colors.chars() {
        r.move_to(Color::from_char(c));
    }

    println!("Distance traveled easy: {}", r.distance_traveled);
}

fn solve_hard(colors: &String) {
    let mut v: Vec<Color> = colors.chars().map(Color::from_char).collect();
    v.sort();

    let mut r = Robot::new();

    for c in v {
        r.move_to(c);
    }

    println!("Distance traveled hard: {}", r.distance_traveled);
}

fn main() {
    let contents = read_input_for_day(2, false, false);

    solve_easy(&contents);

    solve_hard(&contents);
}
