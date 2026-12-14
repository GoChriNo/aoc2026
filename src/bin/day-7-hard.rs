use aoc;
use aoc::Point2D;
use aoc::linear::LinearSystemSolver;

fn parse_coords(coords: &str) -> (i32, i32) {
    let mut iter = coords.split(",");
    let n1: i32 = iter.next().unwrap().to_string().parse().unwrap();
    let n2: i32 = iter.next().unwrap().to_string().parse().unwrap();
    (n1, n2)
}

fn solve_hard(contents: &str, target: &str) {
    let mut solver: LinearSystemSolver<f64, Point2D<f64>> = LinearSystemSolver::new();

    for line in contents.lines() {
        let mut parts_iter = line.split_whitespace();
        let key = parts_iter.next().unwrap();

        //"is"
        parts_iter.next();

        //check
        let current = parts_iter.next().unwrap();

        if current == "at" {
            let (x, y) = parse_coords(parts_iter.next().unwrap());
            solver.add_equation(vec![(1.0, key)], Point2D::from(x as f64, y as f64));
        } else if current == "between" {
            let key2 = parts_iter.next().unwrap();

            // and
            parts_iter.next();

            let key3 = parts_iter.next().unwrap();

            solver.add_equation(vec![(1.0, key2), (1.0, key3), (-2.0, key)], Point2D::new());
        } else {
            let (x, y) = parse_coords(current);

            //from
            parts_iter.next();

            let key2 = parts_iter.next().unwrap();

            solver.add_equation(vec![(1.0, key), (-1.0, key2)], Point2D::from(x as f64, y as f64));
        }
    }

    solver.solve();

    println!("result: {}: {}", target, solver.get_result_for(target));
}


//this solution works for hard and easy
fn main() {
    let contents = aoc::read_input_for_day(7, false, false);
    solve_hard(&contents, "X");
}
