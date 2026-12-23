use std::vec;

use aoc::{self, read_input_for_day};

fn should_update(line: &Vec<&str>, acc: i64) -> bool {
    if line.len() <= 5 {
        return true;
    }

    if line[7] == "<" {
        return acc < line[8].to_string().parse::<i64>().unwrap();
    } else {
        return acc > line[8].to_string().parse::<i64>().unwrap();
    }
}

fn solve_easy(contents: &str) {
    let mut acc: i64 = 2026;

    for line in contents.lines() {
        let line: Vec<&str> = line.split_whitespace().collect();
        if should_update(&line, acc) {
            if line[3] == "+" {
                acc += line[4].to_string().parse::<i64>().unwrap();
            } else {
                acc = line[2].to_string().parse::<i64>().unwrap() - acc;
            }
        }
    }

    println!("result: {acc}");
}

fn get_new_acc_range_1(acc_ranges: &Vec<(i64, i64)>, comparison_v: i64, comparison_operation: &str) -> Vec<i64> {
    let mut new_acc_ranges: Vec<i64> = Vec::new();

    if comparison_operation == "<" {
        for acc_range in acc_ranges.iter() {
            if acc_range.0 >= comparison_v {
                new_acc_ranges.push(acc_range.0);
                new_acc_ranges.push(acc_range.1);
            } else if acc_range.1 < comparison_v {
                continue;
            } else {
                new_acc_ranges.push(comparison_v);
                new_acc_ranges.push(acc_range.1);
            }
        }
    } else {
        for acc_range in acc_ranges.iter() {
            if acc_range.1 <= comparison_v {
                new_acc_ranges.push(acc_range.0);
                new_acc_ranges.push(acc_range.1);
            } else if acc_range.0 > comparison_v {
                continue;
            } else {
                new_acc_ranges.push(acc_range.0);
                new_acc_ranges.push(comparison_v);
            }
        }
    }
    new_acc_ranges
}

fn get_new_acc_range_2(
    acc_ranges: &Vec<(i64, i64)>,
    v: i64,
    operation: &str,
    comparison_v: i64,
    comparison_operation: &str,
) -> Vec<i64> {
    let mut new_acc_ranges: Vec<i64> = Vec::new();

    let x = match operation {
        "+" => v + comparison_v,
        _ => v - comparison_v,
    };

    if comparison_operation == "<" {
        if operation == "+" {
            for acc_range in acc_ranges.iter() {
                let update_range = (acc_range.0 - v, acc_range.1 - v);
                if acc_range.1 < x {
                    new_acc_ranges.push(update_range.0);
                    new_acc_ranges.push(update_range.1);
                } else if acc_range.0 >= x {
                    continue;
                } else {
                    new_acc_ranges.push(update_range.0);
                    new_acc_ranges.push(comparison_v - 1);
                }
            }
        } else {
            for acc_range in acc_ranges.iter().rev() {
                let update_range = (v - acc_range.0, v - acc_range.1);
                if acc_range.0 > x {
                    new_acc_ranges.push(update_range.1);
                    new_acc_ranges.push(update_range.0);
                } else if acc_range.1 <= x {
                    continue;
                } else {
                    new_acc_ranges.push(update_range.1);
                    new_acc_ranges.push(comparison_v - 1);
                }
            }
        }
    } else {
        if operation == "+" {
            for acc_range in acc_ranges.iter() {
                let update_range = (acc_range.0 - v, acc_range.1 - v);
                if acc_range.0 > x {
                    new_acc_ranges.push(update_range.0);
                    new_acc_ranges.push(update_range.1);
                } else if acc_range.1 <= x {
                    continue;
                } else {
                    new_acc_ranges.push(comparison_v + 1);
                    new_acc_ranges.push(update_range.1);
                }
            }
        } else {
            for acc_range in acc_ranges.iter().rev() {
                let update_range = (v - acc_range.0, v - acc_range.1);
                if acc_range.1 < x {
                    new_acc_ranges.push(update_range.1);
                    new_acc_ranges.push(update_range.0);
                } else if acc_range.0 >= x {
                    continue;
                } else {
                    new_acc_ranges.push(comparison_v + 1);
                    new_acc_ranges.push(update_range.0);
                }
            }
        }
    }

    new_acc_ranges
}

fn solve_hard(contents: &str) {
    let mut acc_ranges: Vec<(i64, i64)> = vec![(2026, 2026)];

    for line in contents.lines().rev() {
        //if i > 70 {panic!()}
        let line: Vec<&str> = line.split_whitespace().collect();

        let operation = line[3];
        let v = match operation {
            "+" => line[4].to_string().parse::<i64>().unwrap(),
            _ => line[2].to_string().parse::<i64>().unwrap(),
        };

        let mut new_acc_ranges: Vec<(i64, i64)> = Vec::new();

        if line.len() <= 5 {
            //sorted => sorted
            if operation == "+" {
                for acc_range in &acc_ranges {
                    new_acc_ranges.push((acc_range.0 - v, acc_range.1 - v));
                }
            } else {
                for acc_range in acc_ranges.iter().rev() {
                    new_acc_ranges.push((v - acc_range.1, v - acc_range.0));
                }
            }
        } else {
            let comparison_operation = line[7];
            let comparison_v: i64 = line[8].to_string().parse().unwrap();

            let nar1 = get_new_acc_range_1(&acc_ranges, comparison_v, comparison_operation);
            let nar2 = get_new_acc_range_2(&acc_ranges, v, operation, comparison_v, comparison_operation);

            let mut i = 0;
            let mut j = 0;

            let mut current_start = 0;
            let mut current_end = 0;
            while i < nar1.len() || j < nar2.len() {
                let j_available = j < nar2.len();
                let i_available = i < nar1.len();

                let mut first;
                if !j_available || (i_available && nar1[i] < nar2[j]) {
                    current_start = nar1[i];
                    current_end = nar1[i + 1];
                    i += 2;
                    first = true;
                } else {
                    current_start = nar2[j];
                    current_end = nar2[j + 1];
                    j += 2;
                    first = false;
                }

                while i < nar1.len() || j < nar2.len() {
                    if i >= nar1.len() || (j < nar2.len() && first) {
                        if nar2[j] <= current_end + 1 {
                            if nar2[j + 1] > current_end {
                                current_end = nar2[j + 1];
                                first = false;
                            }
                            j += 2;
                        } else {
                            new_acc_ranges.push((current_start, current_end));
                            break;
                        }
                    } else {
                        if nar1[i] <= current_end + 1 {
                            if nar1[i + 1] > current_end {
                                current_end = nar1[i + 1];
                                first = true;
                            }
                            i += 2;
                        } else {
                            new_acc_ranges.push((current_start, current_end));
                            break;
                        }
                    }
                }
            }
            new_acc_ranges.push((current_start, current_end));
        }
        acc_ranges = new_acc_ranges;
    }

    let mut count = 0;

    for acc_range in acc_ranges {
        count += acc_range.1 - acc_range.0 + 1;
    }

    println!("Result hard: {count}");
}

fn main() {
    let contents = read_input_for_day(11, false, false);
    solve_easy(&contents);
    //solve_hard_compare(&contents);
    solve_hard(&contents);
}
