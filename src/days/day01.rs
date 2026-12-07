use crate::days::Day;
use crate::util::number::parse_u32;
use anyhow::Result;
use std::array;
use std::collections::HashMap;

pub const DAY1: Day = Day { puzzle1, puzzle2 };

fn puzzle1(input: &str) -> Result<String> {
    let ids = parse_input(input)?;
    let top = collect_top_three_items(&ids, true);

    Ok(format!("{}", top[0] * top[1] * top[2]))
}

fn puzzle2(input: &str) -> Result<String> {
    let ids = parse_input(input)?;
    let bottom = collect_top_three_items(&ids, false);

    Ok(format!("{}", bottom[0] * bottom[1] * bottom[2]))
}

fn parse_input(input: &str) -> Result<Vec<u32>> {
    input.lines().map(parse_u32).collect()
}

fn collect_top_three_items(list: &[u32], top: bool) -> [u32; 3] {
    let mut map: HashMap<u32, u32> = HashMap::new();

    for &value in list {
        *map.entry(value).or_insert(0) += 1;
    }

    let mut sorted: Vec<_> = map.into_iter().collect();
    sorted.sort_by(|(_, va), (_, vb)| if top { vb.cmp(va) } else { va.cmp(vb) });

    array::from_fn(|i| sorted.get(i).map_or(1, |(k, _)| *k))
}

#[cfg(test)]
mod tests {
    use crate::days::day01::{collect_top_three_items, parse_input};

    const EXAMPLE_INPUT: &str = "\
        57\n\
        57\n\
        55\n\
        57\n\
        76\n\
        78\n\
        57\n\
        45\n\
        43\n\
        78\n\
        43\n\
        76\n\
        43\n\
        78\n\
        57\n\
        45\n\
        57\n\
        76\n\
        43\n\
        43\n\
        76\
    ";

    #[test]
    fn test_parse_input() {
        let res = parse_input(EXAMPLE_INPUT);

        assert!(res.is_ok());
        assert_eq!(
            res.unwrap(),
            vec![
                57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76
            ]
        );
    }

    #[test]
    fn test_collect_top_three_items() {
        let input = parse_input(EXAMPLE_INPUT).unwrap();

        let top = collect_top_three_items(&input, true);
        assert_eq!(top[0] * top[1] * top[2], 186276);

        let bottom = collect_top_three_items(&input, false);
        assert_eq!(bottom[0] * bottom[1] * bottom[2], 193050);
    }
}
