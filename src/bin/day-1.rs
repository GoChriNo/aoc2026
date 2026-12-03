use aoc::read_input_for_day;

fn main() {
    let contents = read_input_for_day(1, false, false);


    let mut id_count: [i32; 1000] = [0;1000];


    for line in contents.lines() {
        let current_id: usize = line.parse().unwrap();
        id_count[current_id] += 1;
    }


    let mut top_3_ids: [i32; 3] = [-1, -1, -1];
    let mut top_3_id_counts: [i32; 3] = [0, 0, 0];

    let mut least_3_ids: [i32; 3] = [-1, -1, -1];
    let mut least_3_id_counts: [i32; 3] = [i32::MAX, i32::MAX, i32::MAX];

    //loop for first start (top counts)
    for id in 0..1000i32 {
        let current_count = id_count[id as usize];
        if current_count < top_3_id_counts[2] {
            continue;
        }
        if current_count < top_3_id_counts[1] {
            //new
            top_3_ids[2] = id;
            top_3_id_counts[2] = current_count;
            continue;
        }
        if current_count < top_3_id_counts[0] {
            //move
            top_3_ids[2] = top_3_ids[1];
            top_3_id_counts[2] = top_3_id_counts[1];
            //new
            top_3_ids[1] = id;
            top_3_id_counts[1] = current_count;
            continue;
        }
        //move
        top_3_ids[2] = top_3_ids[1];
        top_3_id_counts[2] = top_3_id_counts[1];
        //move
        top_3_ids[1] = top_3_ids[0];
        top_3_id_counts[1] = top_3_id_counts[0];
        //new
        top_3_ids[0] = id;
        top_3_id_counts[0] = current_count;
        
    }

    //loop for second star (least counts)
    for id in 0..1000i32 {
        let current_count = id_count[id as usize];
        if current_count == 0 {
            continue;
        }
        if current_count > least_3_id_counts[2] {
            continue;
        }
        if current_count > least_3_id_counts[1] {
            //new
            least_3_ids[2] = id;
            least_3_id_counts[2] = current_count;
            continue;
        }
        if current_count > least_3_id_counts[0] {
            //move
            least_3_ids[2] = least_3_ids[1];
            least_3_id_counts[2] = least_3_id_counts[1];
            //new
            least_3_ids[1] = id;
            least_3_id_counts[1] = current_count;
            continue;
        }
        //move
        least_3_ids[2] = least_3_ids[1];
        least_3_id_counts[2] = least_3_id_counts[1];
        //move
        least_3_ids[1] = least_3_ids[0];
        least_3_id_counts[1] = least_3_id_counts[0];
        //new
        least_3_ids[0] = id;
        least_3_id_counts[0] = current_count;
        
    }


    println!("result easy: {}", top_3_ids[0] * top_3_ids[1] * top_3_ids[2]);
    println!("result hard: {}", least_3_ids[0] * least_3_ids[1] * least_3_ids[2]);
}