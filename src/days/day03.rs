use crate::days::Day;
use crate::util::geometry::Point;
use crate::util::readonly_grid::ReadonlyGrid;
use anyhow::{Error, Result, bail};
use std::str::FromStr;

pub const DAY3: Day = Day { puzzle1, puzzle2 };

fn puzzle1(input: &str) -> Result<String> {
    let forest: Forest = input.parse()?;

    Ok(forest.count_squares().to_string())
}

fn puzzle2(input: &str) -> Result<String> {
    let forest: Forest = input.parse()?;

    Ok(forest.count_squares_with_rotation().to_string())
}

#[derive(Eq, PartialEq, Copy, Clone, Debug, Default)]
enum Tile {
    #[default]
    Empty,
    Tree,
}

type Forest = ReadonlyGrid<Tile>;

impl Forest {
    pub fn count_squares(&self) -> usize {
        self.count_squares_impl(false)
    }

    pub fn count_squares_with_rotation(&self) -> usize {
        self.count_squares_impl(true)
    }

    fn count_squares_impl(&self, allow_rotations: bool) -> usize {
        self.bounds
            .x()
            .flat_map(|x| {
                self.bounds
                    .y()
                    .map(move |y| self.count_squares_from((x, y).into(), allow_rotations))
            })
            .sum()
    }

    fn count_squares_from(&self, top_left: Point, allow_rotations: bool) -> usize {
        if self.get(top_left) != Some(&Tile::Tree) {
            return 0;
        }

        let max_width = self.bounds.right() - top_left.x;
        let max_height = self.bounds.bottom() - top_left.y;

        (1..=max_width)
            .map(|dx| {
                let max_dy = if allow_rotations {
                    (top_left.x - self.bounds.left).min(max_height - dx)
                } else {
                    0
                };
                (0..=max_dy)
                    .filter(|&y_size| self.makes_square_of_trees(top_left, dx, y_size))
                    .count()
            })
            .sum()
    }

    /// Check if the given start (assumed to be a tree) with the given offsets, makes a square of trees
    fn makes_square_of_trees(&self, start: Point, dx: isize, dy: isize) -> bool {
        self.get(start + (dx - dy, dx + dy)) == Some(&Tile::Tree)
            && self.get(start + (dx, dy)) == Some(&Tile::Tree)
            && self.get(start + (-dy, dx)) == Some(&Tile::Tree)
    }
}

impl FromStr for Tile {
    type Err = Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "." => Ok(Tile::Empty),
            "#" => Ok(Tile::Tree),
            _ => bail!("Invalid tile {}", s),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_squares() {
        assert_eq!(Forest::from_str(INPUT_1).unwrap().count_squares(), 1);
        assert_eq!(Forest::from_str(INPUT_2).unwrap().count_squares(), 1);
        assert_eq!(Forest::from_str(INPUT_3).unwrap().count_squares(), 2);
        assert_eq!(Forest::from_str(INPUT_4).unwrap().count_squares(), 2);
        assert_eq!(Forest::from_str(INPUT_5).unwrap().count_squares(), 5);
        assert_eq!(Forest::from_str(INPUT_6).unwrap().count_squares(), 30);
    }

    #[test]
    fn test_count_squares_with_rotation() {
        assert_eq!(
            Forest::from_str(INPUT_1)
                .unwrap()
                .count_squares_with_rotation(),
            1
        );
        assert_eq!(
            Forest::from_str(INPUT_2)
                .unwrap()
                .count_squares_with_rotation(),
            1
        );
        assert_eq!(
            Forest::from_str(INPUT_3)
                .unwrap()
                .count_squares_with_rotation(),
            2
        );
        assert_eq!(
            Forest::from_str(INPUT_4)
                .unwrap()
                .count_squares_with_rotation(),
            4
        );
        assert_eq!(
            Forest::from_str(INPUT_7)
                .unwrap()
                .count_squares_with_rotation(),
            5
        );
        assert_eq!(
            Forest::from_str(INPUT_9)
                .unwrap()
                .count_squares_with_rotation(),
            6
        );
        assert_eq!(
            Forest::from_str(INPUT_8)
                .unwrap()
                .count_squares_with_rotation(),
            196
        );
    }

    const INPUT_1: &str = "\
        #...#\n\
        .....\n\
        .....\n\
        .....\n\
        #...#\
    ";

    const INPUT_2: &str = "\
        .#..#\n\
        .....\n\
        .....\n\
        .#..#\n\
        .....\
    ";

    const INPUT_3: &str = "\
        #..#\n\
        .##.\n\
        .##.\n\
        #..#\
    ";

    const INPUT_4: &str = "\
        #...#..\n\
        .......\n\
        ..#...#\n\
        .......\n\
        #...#..\n\
        .......\n\
        ..#...#\
    ";

    const INPUT_5: &str = "\
        #.#.#\n\
        .....\n\
        #.#.#\n\
        .....\n\
        #.#.#\
    ";

    const INPUT_6: &str = "\
        #####\n\
        #####\n\
        #####\n\
        #####\n\
        #####\
    ";

    const INPUT_7: &str = "\
        #.###\n\
        .##.#\n\
        ##.##\n\
        .#.#.\n\
        .##.#\
    ";

    const INPUT_8: &str = "\
        #######\n\
        #######\n\
        #######\n\
        #######\n\
        #######\n\
        #######\n\
        #######\
    ";

    const INPUT_9: &str = "\
        ..#....\n\
        ....#..\n\
        .#....#\n\
        ...#...\n\
        #....#.\n\
        ..#....\n\
        ....#..\
    ";
}
