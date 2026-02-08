use std::fs;

pub fn run_day3() {

    let input_path = ".\\input\\3";
    println!("Reading file {}", input_path);

    let raw_input = fs::read_to_string(input_path).expect("Error in reading file");

    let input = raw_input
            .split_terminator("\n") //assume LF over CRLF
            .collect::<Vec<&str>>();

    println!("Total Joltage (Part 1): {}", get_total_joltage(&input));
    println!("Total Joltage (Part 2): {}", get_total_joltage_12(&input));
}

/*
 * NOTES: Joltage range  11~99
 */
fn get_total_joltage(input: &Vec<&str>) -> u64 {
    let mut sum = 0;
    for bank in input {
        let mut highest_num_tens = 0;
        let mut tens_index:usize = 0;
        let mut highest_num_ones = 0;

        // Tens
        for (index, battery) in bank.chars().enumerate() {
            if index == (bank.len() - 1) {
                continue;
            }
            if battery.to_digit(10).unwrap() > highest_num_tens {
                highest_num_tens = battery.to_digit(10).unwrap();
                tens_index = index;
            }
        }

        // Ones
        for battery in bank.chars().skip(tens_index+1) {
            if battery.to_digit(10).unwrap() > highest_num_ones {
                highest_num_ones = battery.to_digit(10).unwrap();
            }
        }

        let total_joltage:u64 = (highest_num_tens*10 + highest_num_ones).into();
        sum += total_joltage;
    }

    sum
}

fn get_total_joltage_12(input: &Vec<&str>) -> u64 {
    let mut sum = 0;

    for bank in input {
        sum += get_joltage_12(bank);
    }

    sum
}

/*
 * NOTES: Joltage range  11~99
 */
fn get_joltage_12(bank: &str) -> u64 {
    let mut temp:Vec<char> = vec![];
    let mut c_start_cursor = 0;
    let mut end_cursor = bank.len() - 11;

    for _ in 1..=12 {
        let mut highest_num = 0;
        let mut highest_index = 0;
        let mut highest_num_char = '0';

        for (index, battery) in bank.chars().enumerate().skip(c_start_cursor) {
            if index >= (end_cursor) { // end_cursor is decoupled from range limit
                continue;
            }

            if battery.to_digit(10).unwrap() > highest_num {
                highest_num = battery.to_digit(10).unwrap();
                highest_num_char = battery;
                highest_index = index;
            }
        }

        temp.push(highest_num_char);
        c_start_cursor = highest_index+1;
        end_cursor += 1;
    }

    temp
        .into_iter()
        .collect::<String>()
        .parse::<u64>()
        .expect("Parse to u64 failed")
}