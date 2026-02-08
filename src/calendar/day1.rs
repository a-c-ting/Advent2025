use std::fs;
use std::cmp;

pub fn run_day1() {

    let input_path = ".\\input\\1";
    println!("Reading file {}", input_path);

    let raw_input = fs::read_to_string(input_path).expect("Error in reading file");

    let input = raw_input
            .split_whitespace()
            .map(|x| {
                let (d, c) = x.split_at(1);
                (d, c.parse::<isize>().unwrap())
            })
            .collect::<Vec<(&str, isize)>>();

    entrance_decoder(input);
}

/** NOTES:
 * Input provided is limited to 3 digits, so rem_euclid() should be able to handle it well.
 * */
fn entrance_decoder(input: Vec<(&str, isize)>) {
    let mut last_click_zero = 0;
    let mut current_pointer: isize = 50;
    let mut rotation_click_zero = 0;

    for (direction, clicks) in input {
        let mut ctr = 0;
        let mut czc;
        if direction == "L" {
            czc = (current_pointer - clicks).abs() / 100;

            // To account for the zero click when going from positive to negative (zero crossing)
            if (current_pointer - clicks < 0) && (current_pointer != 0) {
                czc += 1;
            }

            current_pointer = (current_pointer - clicks).rem_euclid(100);
        } else {
            czc = (current_pointer + clicks).abs() / 100;

            current_pointer = (current_pointer + clicks).rem_euclid(100);
        }
        if current_pointer == 0 {
            ctr += 1;
            czc = cmp::max(0, czc-1); //remove last clicks zero
        }
        // println!("{} {}", ctr, czc);

        last_click_zero += ctr;
        rotation_click_zero += czc;
    }

    println!(
        "Last click zeroes (Part 1): {}\nMid-rotation zeroes: {}\nTotal zero clicks (Part 2): {}",
        last_click_zero,
        rotation_click_zero,
        last_click_zero + rotation_click_zero,
    );
}

