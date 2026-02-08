use std::fs;

pub fn run_day6() {
    let input_path = ".\\input\\6";
    println!("Reading file {}", input_path);

    let input_raw = fs::read_to_string(input_path).expect("Error in reading file");

    println!("(Part 1) Total {}", compute(&input_raw));
    println!("(Part 2) Total {}", corrected_compute(&input_raw));
}

fn compute(input_raw: &str) -> usize {
    let mut line_iter = input_raw.lines();

    let operation_list = line_iter
        .next_back()
        .expect("Obtaining Operation List failed.")
        .split_ascii_whitespace()
        .collect::<Vec<&str>>();

    let problem_count = operation_list.len();
    let operand_count = line_iter.clone().count();

    let mut number_list: Vec<usize> = vec![0; problem_count * operand_count];

    for (line_index, line_of_numbers) in line_iter.enumerate() {
        let nums = line_of_numbers
            .split_ascii_whitespace()
            .map(|x| x.parse::<usize>().expect("Number Parsing Failed."))
            .collect::<Vec<usize>>();

        for (nums_index, num) in nums.iter().enumerate() {
            number_list[line_index + operand_count* (nums_index % problem_count)] = *num;
        }
    }

    let mut total = 0;
    for (index, operator) in operation_list.iter().enumerate() {
        let mut result:usize = if *operator == "*" { 1 } else { 0 };

        let l_limit = index * operand_count;
        let h_limit = (index+1) * operand_count - 1;

        for x in &number_list[l_limit..=h_limit] {
            match *operator {
                "+" => { result += *x },
                "*" => { result *= *x},
                _ => { panic!("Impossible happened.") }
            }
        }

        total += result;
    }

    total
}

fn corrected_compute(input_raw: &str) -> usize {
    let mut total = 0;
    let mut line_iter = input_raw.lines();

    let operation_list = line_iter
        .next_back()
        .expect("Obtaining Operations List failed.")
        .split_ascii_whitespace()
        .collect::<Vec<&str>>();

    // info for indexing
    let digit_count = line_iter.clone().count();
    let full_len_count = line_iter.clone().next().expect("Grid count failed").len(); //.lines() removed '\n'

    // Add "space" separator at the end coz that's my problem trigger
    let mut rebuilt_array_bytes: Vec<u8> = vec![32; digit_count * full_len_count + digit_count];

    // Rebuilding into 2D via index arithmetic
    for (l_index, line) in line_iter.enumerate() {
        for (c_index, c) in line.chars().enumerate() {
            rebuilt_array_bytes[l_index + digit_count*c_index] = c as u8;
        }
    }

    /* * NOTES:
     * 1. Gather digits until it reaches max digit (inc. padding)
     * 2. If not a separator, remove padding, convert, then store value
     * 3. If seperator, do operations on all stored values
     * */
    let mut temp_num: Vec<u8> = Vec::new();
    let mut operand_set: Vec<usize> = Vec::new();
    let mut problem_index = 0;
    // Processing problems
    for (index, b) in rebuilt_array_bytes.iter().enumerate() {
        // Rebuilt Array is arrange so a single vertical line is a number.
        // We go from top-down, left-to-right in terms of index transformation.
        // Taking a single problem on the example input, we would have:
        //     (x = space)
        //
        // actual          indices in the vector
        // 1 2 3 x         0 3 6 9
        // x 4 5 x         1 4 7 10
        // x x 6 x         2 5 8 11
        if index % digit_count < digit_count - 1 {
            temp_num.push(*b);
        } else {
            temp_num.push(*b);

            let separator: Vec<u8> = vec![32u8; digit_count];
            if str::from_utf8(&temp_num) == str::from_utf8(&separator) {
                // add all in operand set
                let mut result:usize = if operation_list[problem_index] == "*" { 1 } else { 0 };

                for x in &operand_set {
                    match operation_list[problem_index] {
                        "+" => { result += x },
                        "*" => { result *= x },
                        _ => { panic!("Impossible happened.") }
                    }
                }

                problem_index += 1;
                operand_set.clear(); // new problem
                total += result;
            } else {
                // combine the number and convert to usize
                operand_set.push(
                    str::from_utf8(&temp_num)
                        .expect("U8 conversion failed")
                        .trim()
                        .parse::<usize>()
                        .expect("Parse failed")
                    );
            }

            temp_num.clear(); // new number
        }
    }

    total
}
