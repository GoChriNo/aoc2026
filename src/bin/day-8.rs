use std::collections::HashMap;

use aoc;

fn extend(input: &mut Vec<char>, n: usize) {
    // no checks

    for i in 0..n {
        input.push(input[2 * n - 2 - i]);
    }
}

fn solve_easy(contents: &str) {
    let lines: Vec<&str> = contents.lines().collect();
    let seed: Vec<char> = lines[0].split_whitespace().collect::<Vec<&str>>()[1].chars().collect();
    let passsword_start: usize = lines[1].split_whitespace().collect::<Vec<&str>>()[2]
        .to_string()
        .parse()
        .unwrap();
    let password_len: usize = lines[2].split_whitespace().collect::<Vec<&str>>()[2]
        .to_string()
        .parse()
        .unwrap();

    let target_len = passsword_start + password_len - 1;

    let mut generator = seed.clone();

    let mut n = 1;
    while generator.len() < target_len {
        extend(&mut generator, n);
        n += 1;
    }

    let password: String = generator[(passsword_start - 1)..(target_len)].iter().collect();

    println!("password: {password}");
}

// Vieta formulas
fn get_n_for_len(extension_len: i64) -> i64 {
    let n = (2.0 * extension_len as f64).sqrt().floor() as i64;
    if n * (n + 1) >= 2 * extension_len {
        return n;
    } else {
        return n + 1;
    }
}

fn solve_for(position: i64, seed_len: i64, generator: &mut HashMap<i64, char>) {
    if position < seed_len || generator.contains_key(&position) {
        return;
    }

    let n = get_n_for_len(position + 1 - seed_len);
    let m = n - 1 + ((n * n + n) / 2 + seed_len - position) - 1;
    solve_for(m, seed_len, generator);
    generator.insert(position, *generator.get(&m).unwrap());
}

fn solve_hard(contents: &str) {
    let lines: Vec<&str> = contents.lines().collect();
    let seed: Vec<char> = lines[0].split_whitespace().collect::<Vec<&str>>()[1].chars().collect();
    let password_start: i64 = lines[1].split_whitespace().collect::<Vec<&str>>()[2]
        .to_string()
        .parse()
        .unwrap();
    let password_len: i64 = lines[2].split_whitespace().collect::<Vec<&str>>()[2]
        .to_string()
        .parse()
        .unwrap();

    let mut generator: HashMap<i64, char> = HashMap::new();

    for (i, s) in seed.iter().enumerate() {
        generator.insert(i as i64, *s);
    }

    let password_start = 100000000000000 + password_start;

    for c in 0..password_len {
        solve_for(password_start - 1 + c, seed.len() as i64, &mut generator);
    }

    let mut password: Vec<char> = Vec::new();

    for i in password_start - 1..password_start + password_len - 1 {
        password.push(*generator.get(&i).unwrap());
    }

    let password: String = password.iter().collect();

    println!("password: {password}");
}

fn main() {
    let contents = aoc::read_input_for_day(8, false, false);
    solve_easy(&contents);
    solve_hard(&contents);
}
