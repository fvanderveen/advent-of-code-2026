use anyhow::{Result, bail};

mod day01;
use day01::DAY1;
mod day02;
use day02::DAY2;
mod day03;
use day03::DAY3;
// « add day import »

pub struct Day {
    pub puzzle1: fn(input: &str) -> Result<String>,
    pub puzzle2: fn(input: &str) -> Result<String>,
}

pub fn get_day(day: usize) -> Result<Day> {
    match day {
        1 => Ok(DAY1),
        2 => Ok(DAY2),
        3 => Ok(DAY3),
        // « add day match »
        _ => bail!("No implementation yet for day {}", day),
    }
}
