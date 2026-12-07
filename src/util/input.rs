use anyhow::{Context, Result};
use std::fs::read_to_string;

pub fn read_input(day: usize) -> Result<String> {
    let input_path = format!("resources/day{:02}.txt", day);

    Ok(read_to_string(&input_path)
        .with_context(|| format!("Input for day {} not found", day))?
        .trim_end()
        .to_owned())
}
