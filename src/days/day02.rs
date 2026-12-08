use crate::days::Day;
use anyhow::{Result, bail};

pub const DAY2: Day = Day { puzzle1, puzzle2 };

fn puzzle1(input: &str) -> Result<String> {
    let program = parse_program(input)?;
    let result = compute_program_distance(&program);

    Ok(result.to_string())
}
fn puzzle2(input: &str) -> Result<String> {
    let program = parse_program(input)?;
    let result = optimize_distance(&program);

    Ok(result.to_string())
}

#[derive(Eq, PartialEq, Copy, Clone, Debug)]
enum WayPoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl WayPoint {
    fn distance(self, other: Self) -> usize {
        let idx_self = self.to_usize();
        let idx_other = other.to_usize();

        (idx_other + 5 - idx_self) % 6 + 1
    }

    fn to_usize(self) -> usize {
        self as usize
    }
}

fn parse_program(input: &str) -> Result<Vec<WayPoint>> {
    input.chars().map(|c| c.try_into()).collect()
}

fn compute_program_distance(program: &[WayPoint]) -> usize {
    program
        .iter()
        .scan(WayPoint::Red, |cur, &dest| {
            let distance = cur.distance(dest);
            *cur = dest;
            Some(distance)
        })
        .sum()
}

fn optimize_distance(program: &[WayPoint]) -> usize {
    // To get the best distance, we re-arrange the program to make each step as long as possible.
    // Since we start on red, we start with all red waypoints
    // From there, Violet is furthest, so those are all used, etc.
    let mut counts = [0usize; 6];

    for point in program {
        counts[point.to_usize()] += 1;
    }

    let mut distance = 0;
    let mut last = WayPoint::Red;

    for waypoint in [
        WayPoint::Red,
        WayPoint::Violet,
        WayPoint::Blue,
        WayPoint::Green,
        WayPoint::Yellow,
        WayPoint::Orange,
    ] {
        let count = counts[waypoint.to_usize()];
        if count != 0 {
            distance += last.distance(waypoint);
            distance += (count - 1) * waypoint.distance(waypoint);
            last = waypoint;
        }
    }

    distance
}

impl TryFrom<char> for WayPoint {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(WayPoint::Red),
            'o' => Ok(WayPoint::Orange),
            'y' => Ok(WayPoint::Yellow),
            'g' => Ok(WayPoint::Green),
            'b' => Ok(WayPoint::Blue),
            'v' => Ok(WayPoint::Violet),
            _ => bail!("Invalid Way Point: {}", value),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_waypoints() {
        assert_eq!(
            parse_program("oybbg").unwrap(),
            vec![
                WayPoint::Orange,
                WayPoint::Yellow,
                WayPoint::Blue,
                WayPoint::Blue,
                WayPoint::Green
            ]
        );
    }

    #[test]
    fn test_compute_program_distance() {
        let testcases = vec![
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ];

        for (program, distance) in testcases {
            assert_eq!(
                compute_program_distance(&parse_program(program).unwrap()),
                distance,
                "Program {} should yield {}",
                program,
                distance
            );
        }
    }

    #[test]
    fn test_waypoint_distance() {
        assert_eq!(WayPoint::Red.distance(WayPoint::Red), 6);
        assert_eq!(WayPoint::Red.distance(WayPoint::Violet), 5);
        assert_eq!(WayPoint::Red.distance(WayPoint::Blue), 4);
        assert_eq!(WayPoint::Blue.distance(WayPoint::Blue), 6);
        assert_eq!(WayPoint::Blue.distance(WayPoint::Yellow), 4);
    }

    #[test]
    fn test_optimize_distance() {
        let testcases = vec![
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];

        for (program, distance) in testcases {
            assert_eq!(
                optimize_distance(&parse_program(program).unwrap()),
                distance,
                "Program {} should yield {}",
                program,
                distance
            );
        }
    }
}
