use crate::days::Day;
use anyhow::Result;

pub const DAY4: Day = Day { puzzle1, puzzle2 };

fn puzzle1(input: &str) -> Result<String> {
    Ok(input
        .lines()
        .map(compute_barcode_print_instructions)
        .sum::<usize>()
        .to_string())
}
fn puzzle2(input: &str) -> Result<String> {
    Ok(compute_barcode_print_instructions(&input.lines().collect::<String>()).to_string())
}

/// Compute the amount of instructions (that will be repeated) to allow printing the given barcode.
/// A barcode consists of colors ('r', 'o', 'y', etc.) and wildcards ('?') which can be any color.
fn compute_barcode_print_instructions(barcode: &str) -> usize {
    (1..barcode.len())
        .find(|&i| can_print_with_instructions(barcode, i))
        .unwrap_or(barcode.len())
}

/// Since we figured out we can print with N instructions as long as there is no overlap with
/// different characters based on the remainder of their index in barcode from the number of instructions.
fn can_print_with_instructions(barcode: &str, instructions: usize) -> bool {
    let mut buckets: Vec<Option<char>> = Vec::from_fn(instructions, |_| None);

    for (idx, c) in barcode.chars().enumerate() {
        if c == '?' {
            continue;
        }
        let instruction_idx = idx % instructions;
        let char_at_idx = buckets.get_mut(instruction_idx).unwrap().get_or_insert(c);
        if *char_at_idx != c {
            return false;
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_barcode_print_instructions() {
        assert_eq!(compute_barcode_print_instructions("rgbrgbrgbr"), 3);
        assert_eq!(compute_barcode_print_instructions("?rv"), 2);
        assert_eq!(compute_barcode_print_instructions("o??v???y"), 5);
        assert_eq!(compute_barcode_print_instructions("??bg?v??"), 4);
        assert_eq!(compute_barcode_print_instructions("??b?????"), 1);
        assert_eq!(compute_barcode_print_instructions("???"), 1);
        assert_eq!(
            compute_barcode_print_instructions(
                "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"
            ),
            16
        );
    }
}
