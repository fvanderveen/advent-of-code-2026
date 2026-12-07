use anyhow::{Result, bail};

// « add day import »

pub struct Day {
    pub puzzle1: fn(input: &str) -> Result<String>,
    pub puzzle2: fn(input: &str) -> Result<String>,
}

pub fn get_day(day: usize) -> Result<Day> {
    match day {
        // « add day match »
        _ => bail!("No implementation yet for day {}", day),
    }
}
