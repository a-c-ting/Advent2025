use std::fs;

pub fn run_day2() {

    let input_path = ".\\input\\2";
    println!("Reading file {}", input_path);

    let raw_input = fs::read_to_string(input_path).expect("Error in reading file");

    let input = raw_input
            .trim()
            .split(',')
            .map(|x| {
                let (d, c) = x.split_once('-').unwrap();
                (d.parse::<isize>().unwrap(),
                c.parse::<isize>().unwrap())
            })
            .collect::<Vec<(isize, isize)>>();

    repeated_twice_search(input.clone());
    repeated_n_times_search(input);
}

fn repeated_twice_search(input: Vec<(isize, isize)>) {
    let mut sum = 0;

    for (id_start, id_end) in input {
        for id in id_start..=id_end {
            let dig_len:u32 = id.to_string().len() as u32;
            let a = id.rem_euclid(10isize.pow(dig_len/2));
            let b = id / (10isize.pow(dig_len/2));

            // println!("{} {}", a, b);
            if a==b {
                sum += id;
            }
        }
    }

    println!("Sum of Invalid IDs (Part 1): {}", sum);
}

fn repeated_n_times_search(input: Vec<(isize, isize)>) {
    let mut sum = 0;

    for (id_start, id_end) in input {
        for id in id_start..=id_end {
            let dig_len:u32 = id.to_string().len() as u32;
            let pattern_sizes = get_factors_for_rep(dig_len);

            if let Some(ps) = pattern_sizes
            && check_repeating_pattern(&id.to_string(), ps) {
                sum += id;
            }
        }
    }

    println!("Sum of Invalid IDs (Part 2): {}", sum);
}

fn get_factors_for_rep(input: u32) -> Option<Vec<u32>> {
    let mut factors: Vec<u32> = vec![];

    // number too small for repetition
    if input < 2 {
        return None;
    }

    /*
     * NOTES: Max digit length for a repetition is input/2.
     *        e.g. 12341234 -> 4 digits twice
     */
    for n in 1..=(input/2) {
        if input.rem_euclid(n) == 0 {
            factors.push(n);
        }
    }

    Some(factors)
}

fn check_repeating_pattern(input: &str, reps: Vec<u32>) -> bool {
    for i in reps.iter().rev() {
        let mut iter = input.as_bytes().chunks(*i as usize);
        let repeating_pattern = iter.next().unwrap();
        let mut non_repeat_flag: bool = false;

        for x in iter {
            if x != repeating_pattern {
                non_repeat_flag = true; //pattern broke
                break;
            }
        }

        if !non_repeat_flag {
            return true;
        }
    }

    false
}