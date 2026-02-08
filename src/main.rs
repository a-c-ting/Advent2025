use std::env;
use std::time::Instant;

mod calendar;
mod utils;
use calendar::day1::*;
use calendar::day2::*;
use calendar::day3::*;
use calendar::day4::*;
use calendar::day5::*;
use calendar::day6::*;

fn main() {
    let exec_timer = Instant::now();

    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("\nPlease enter which day to execute.");
        return;
    }
    let target_day = args[1].parse::<i32>().unwrap();
    println!("Executing Day {:?}", target_day);

    match target_day {
        1 => run_day1(),
        2 => run_day2(),
        3 => run_day3(),
        4 => run_day4(),
        5 => run_day5(),
        6 => run_day6(),
        _ => (),
    }

    println!("\nExecution Time: {:.2?}", exec_timer.elapsed());
}
