use std::fs;

fn is_id_valid_pt1(id_int: u64) -> bool {
    let id: String = id_int.to_string();
    if (id.len() % 2) != 0 {
        return true;
    }
    let max_run_size: usize = id.len() / 2; // floor divide;
    let run_size: usize = max_run_size;
    let cur_num = id[0..run_size].parse::<u64>().expect("Failed to parse");
    let next_num = id[run_size..run_size * 2]
        .parse::<u64>()
        .expect("Failed to parse");
    if cur_num == next_num {
        return false;
    }
    return true;
}

fn get_factors(num: u64) -> Vec<usize> {
    let mut factors: Vec<usize> = vec![1];
    for factor in 2..(num / 2 + 1) {
        if (num % factor) == 0 {
            factors.push(usize::try_from(factor).unwrap())
        }
    }
    return factors;
}

fn is_id_valid_pt2(id_int: u64) -> bool {
    let id: String = id_int.to_string();
    let num_len: u64 = u64::from(id_int.checked_ilog10().unwrap_or(0) + 1);
    let runs: Vec<usize> = get_factors(num_len);
    for run_size in runs {
        let num_repeats: usize = (num_len as usize) / run_size;
        let mut matches: Vec<bool> = vec![false; num_repeats - 1];
        for repeat_i in 0..(num_repeats - 1) {
            let cur_num = id[run_size * repeat_i..run_size * (repeat_i + 1)]
                .parse::<u64>()
                .expect("Failed to parse");
            let next_num = id[run_size * (repeat_i + 1)..run_size * (repeat_i + 2)]
                .parse::<u64>()
                .expect("Failed to parse");
            if cur_num == next_num {
                matches[repeat_i] = true
            }
            if matches.iter().all(|x: &bool| *x) {
                return false;
            }
        }
    }
    return true;
}

// fn to check what the bad numbers may be (they were too big for u32!)
fn printerr(x: &str) -> u64 {
    println!("Error at x {}", x);
    return 0_u64;
}

fn safe_parse_str(x: &str) -> u64 {
    let parse_result = x.parse::<u64>();
    let result: u64 = match parse_result {
        Ok(res) => res,
        Err(_) => printerr(x),
    };
    return result;
}

fn main() {
    let binding = fs::read_to_string("./input.txt").expect("Failed to read input data");
    let data = binding.trim_matches(|c| c == ' ' || c == '\n');

    let ranges: Vec<Vec<u64>> = data
        .split(',')
        .map(|x: &str| x.split('-').map(safe_parse_str).collect())
        .collect();

    let mut invalid_ids_pt1: Vec<u64> = Vec::new();
    let mut invalid_ids_pt2: Vec<u64> = Vec::new();
    for range in &ranges {
        for cur_num in range[0]..(range[1] + 1) {
            if !is_id_valid_pt1(cur_num) {
                invalid_ids_pt1.push(cur_num);
            }
            if !is_id_valid_pt2(cur_num) {
                invalid_ids_pt2.push(cur_num);
            }
        }
    }
    let sumof_ids_pt1: u64 = invalid_ids_pt1.iter().map(|&x| x as u64).sum::<u64>();
    println!("Sum of ids for Pt1 is {}", sumof_ids_pt1);
    let sumof_ids_pt2: u64 = invalid_ids_pt2.iter().map(|&x| x as u64).sum::<u64>();
    println!("Sum of ids for Pt2 is {}", sumof_ids_pt2);
}
