use aoc;
use std::collections::HashSet;

fn append(screen: &mut Vec<char>, a: char) {
    if screen.len() == 1 && screen[0] == '0' {
        screen[0] = a;
    } else {
        screen.push(a);
    }
}

fn multiply(screen: &mut Vec<char>, a: i32) {
    let screen_number: i32 = screen.iter().collect::<String>().parse().unwrap();

    screen.clear();
    screen.extend((screen_number * a).to_string().chars());
}

fn divide(screen: &mut Vec<char>, a: i32) {
    let screen_number: i32 = screen.iter().collect::<String>().parse().unwrap();

    screen.clear();
    screen.extend((screen_number / a).to_string().chars());
}

fn replace(screen: &mut Vec<char>, a: char, b: char) {
    for digit in screen.iter_mut() {
        if *digit == a {
            *digit = b;
        }
    }
}

fn octal(screen: &mut Vec<char>) {
    let screen_number: i32 = screen.iter().collect::<String>().parse().unwrap();
    let new_screen_number = format!("{screen_number:o}");
    screen.clear();
    screen.extend(new_screen_number.chars());
}

fn bksp(screen: &mut Vec<char>) {
    screen.pop();

    if screen.len() == 0 {
        screen.push('0');
    }
}

fn apply_function(screen: &mut Vec<char>, f: &str) {
    assert!(f.as_bytes()[0] == b'[');
    assert!(f.as_bytes()[f.len() - 1] == b']');

    let mut core: Vec<char> = f.chars().collect();
    core.pop();
    core.remove(0);

    if core[0] == '*' {
        multiply(screen, core[1..core.len()].iter().collect::<String>().parse().unwrap());
    } else if core[0] == '/' {
        divide(screen, core[1..core.len()].iter().collect::<String>().parse().unwrap());
    } else if core[0] == 'o' {
        octal(screen);
    } else if core[0] == 'b' {
        bksp(screen);
    } else {
        if core.len() > 1 {
            replace(screen, core[0], core[3]);
        } else {
            append(screen, core[0]);
        }
    }
}

fn main() {
    let contents = aoc::read_input_for_day(5, false, false);

    let mut programs: Vec<&str> = Vec::new();

    for slice in contents.split_whitespace() {
        programs.push(slice);
    }

    let n_rounds = 3;

    let mut set_of_screens: HashSet<i32> = HashSet::new();
    set_of_screens.insert(0);

    for _ in 0..n_rounds {
        let mut new_elements: HashSet<i32> = HashSet::new();
        for screen_number in &set_of_screens {
            for program in &programs {
                let mut screen: Vec<char> = screen_number.to_string().chars().collect();
                apply_function(&mut screen, program);

                let updated_screen_number: i32 = screen.iter().collect::<String>().parse().unwrap();
                new_elements.insert(updated_screen_number);
            }
        }
        set_of_screens.extend(new_elements);
    }

    println!("Sum: {}", set_of_screens.iter().sum::<i32>());

    let mut set_of_screens: HashSet<i32> = HashSet::new();
    set_of_screens.insert(0);

    loop {
        let mut new_elements: HashSet<i32> = HashSet::new();
        for screen_number in &set_of_screens {
            for program in &programs {
                let mut screen: Vec<char> = screen_number.to_string().chars().collect();
                apply_function(&mut screen, program);
                if screen.len() <= 4 {
                    let updated_screen_number: i32 = screen.iter().collect::<String>().parse().unwrap();
                    new_elements.insert(updated_screen_number);
                }
            }
        }
        let old_size = set_of_screens.len();
        set_of_screens.extend(new_elements);
        if old_size == set_of_screens.len() {
            break;
        }
    }

    println!("Sum hard: {}", set_of_screens.iter().sum::<i32>());
}
