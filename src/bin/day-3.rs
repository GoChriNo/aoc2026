use aoc;






fn main() {
    let contents = aoc::read_input_for_day(3, false, false);
    

    let mut square_count: u32 = 0;
    let grid: aoc::Grid<char> = aoc::Grid::new_from_input(&contents);

    for (_c1, y1, x1) in grid.iter_on('#') {
        for (_c2, y2, x2) in grid.iter_on('#') {

            if x2 <= x1 || y2 <= y1 {
                continue;
            }

            if x2 - x1 != y2 - y1 {
                continue;
            }

            if grid.get(y1, x2) != Some(&'#') || grid.get(y2, x1) != Some(&'#') {
                continue;
            }
            square_count += 1;
        }
    }

    println!("Count: {}", square_count);

    square_count = 0;

    for (_c1, y1, x1) in grid.iter_on('#') {
        for (_c2, y2, x2) in grid.iter_on('#') {

            if y2 < y1 {
                continue;
            }

            if y2 == y1 && x2 <= x1 {
                continue;
            }
            
            let (x_dist, y_dist) = (x2 - x1, y2 - y1);

            let x_dist_90 = -y_dist;
            let y_dist_90 = x_dist;

            let x3 = x1 + x_dist_90;
            let y3 = y1 + y_dist_90;
            let x4 = x2 + x_dist_90;
            let y4 = y2 + y_dist_90;

            if grid.get(y3, x3) == Some(&'#') && grid.get(y4, x4) == Some(&'#') {
                square_count += 1;
            }

            let x3 = x1 - x_dist_90;
            let y3 = y1 - y_dist_90;
            let x4 = x2 - x_dist_90;
            let y4 = y2 - y_dist_90;

            if grid.get(y3, x3) == Some(&'#') && grid.get(y4, x4) == Some(&'#') {
                square_count += 1;
            }

        }
    }

    println!("Count: {}", square_count / 4);

}