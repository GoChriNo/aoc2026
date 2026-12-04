use aoc;




fn check_for_repeated(slice_len: usize, barcode: &str) -> bool {
    let barcode_len = barcode.len();
    let reps = (barcode_len as f32 / slice_len as f32).ceil() as usize;

    let mut var_slice: Vec<char> = vec!['?'; slice_len];

    let mut matches: bool = true;

    for rep in 0..reps {
        let expansion = reps * slice_len - barcode_len;
        let mut expanded_barcode = barcode.to_string();
        expanded_barcode.push_str(&"?".repeat(expansion));

        let barcode_slice = &expanded_barcode[rep*slice_len..(rep+1)*slice_len];

        matches = true;

        for (i, char) in barcode_slice.chars().enumerate() {

            if char == '?' {
                continue;
            }
            if var_slice[i] == '?' {
                var_slice[i] = char;
                continue;
            }
            if var_slice[i] == char {
                continue;
            }
            matches = false;
            break;
        }

        if matches == false {
            break;
        }

    }

    return matches;
}

fn solve_barcode(line: &str) -> i32 {

    let n = line.len();

    for i in 1..n {
        if check_for_repeated(i, line) {
            return i as i32;
        }
    }

    return n as i32;
}

fn main() {
    let contents = aoc::read_input_for_day(4, false, false);

    let mut count: i32 = 0;

    for line in contents.lines() {
        count += solve_barcode(line);
    }

    println!("Number instructions needed: {}", count);

    let contents_hard = contents.replace('\n', "");

    println!("Number instructions needed: {}", solve_barcode(&contents_hard))

}