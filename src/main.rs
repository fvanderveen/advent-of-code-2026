mod days;
mod util;

use crate::days::Day;
use crate::util::number::parse_usize;
use days::get_day;
use std::env::args;
use std::time::Instant;
use util::input::read_input;

fn print_usage() {
    eprintln!(
        "
Usage: cargo run <command> [<command_arg>, ...]

Commands:
    day <day number> - run the puzzles for the given day.
    add <day number> - add base files and wiring for a new day.
    race             - race through implemented days, keeping track of time.
"
    );
}

fn main() {
    let a: Vec<String> = args().collect();

    match a.get(1).map(String::as_str) {
        Some("race") if a.len() == 2 => {
            let mut day = 1;
            let start = Instant::now();

            while run_day(day) {
                day += 1;
            }

            println!(
                "Finished AoC race: {}ms",
                Instant::now().duration_since(start).as_millis()
            );
        }
        Some("day") if a.len() == 3 => {
            let Some(day) = parse_usize(&a[2]).ok() else {
                panic!("Invalid day number {}", a[2])
            };
            run_day(day);
        }
        Some("add") if a.len() == 3 => {
            let Some(day) = parse_usize(&a[2]).ok() else {
                panic!("Invalid day number {}", a[2])
            };
            add_day(day);
        }
        _ => {
            print_usage();
        }
    }
}

fn run_day(day_num: usize) -> bool {
    let day = match get_day(day_num) {
        Ok(day) => day,
        Err(e) => {
            eprintln!("{:?}", e);
            print_usage();
            return false;
        }
    };
    let input = match read_input(day_num) {
        Ok(input) => input,
        Err(e) => {
            eprintln!(
                "Reading input for day {} failed, please check the input file",
                day_num
            );
            eprintln!("{:?}", e);
            return false;
        }
    };

    // Don't optimize with &&, as we want to run both parts even if one fails.
    let r1 = run_day_part(day_num, &day, Part::Part1, &input);
    let r2 = run_day_part(day_num, &day, Part::Part2, &input);

    r1 && r2
}

enum Part {
    Part1 = 1,
    Part2 = 2,
}

fn run_day_part(day_num: usize, day: &Day, part: Part, input: &str) -> bool {
    let puzzle = match part {
        Part::Part1 => day.puzzle1,
        Part::Part2 => day.puzzle2,
    };

    let puzzle_start = Instant::now();

    match puzzle(input) {
        Ok(res) => {
            println!(
                "Day {} part {} result: {} (took {}ms)",
                day_num,
                part as usize,
                res,
                puzzle_start.elapsed().as_millis()
            );
            true
        }
        Err(err) => {
            eprintln!(
                "Day {} part {} failed: {:?} (took {}ms)",
                day_num,
                part as usize,
                err,
                puzzle_start.elapsed().as_millis()
            );
            false
        }
    }
}

fn add_day(day: usize) {
    // This is going to be fun. Write code to modify the running code! Woohoo!
    match util::create_day::create_day(day) {
        Ok(_) => {
            println!("Successfully added day {}", day);
        }
        Err(e) => {
            panic!("{:?}", e);
        }
    }
}
