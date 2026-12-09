use crate::util::geometry::{Bounds, Point};
use anyhow::{Error, Result, anyhow, ensure};
use std::fmt;
use std::str::FromStr;

#[derive(Eq, PartialEq, Clone)]
pub struct ReadonlyGrid<T> {
    pub bounds: Bounds,
    cells: Vec<T>,
}

impl<T> ReadonlyGrid<T> {
    pub fn from_array<const W: usize, const H: usize>(values: [[T; W]; H]) -> Self {
        Self {
            bounds: Bounds::from_size(W, H),
            cells: values.into_iter().flatten().collect(),
        }
    }

    pub fn from_vec(values: Vec<Vec<T>>) -> Result<Self> {
        let height = values.len();
        let width = values[0].len();

        ensure!(
            values.iter().all(|l| l.len() == width),
            "Not all grid lines have the same width"
        );

        Ok(Self {
            bounds: Bounds::from_size(width, height),
            cells: values.into_iter().flatten().collect(),
        })
    }

    pub fn get(&self, point: Point) -> Option<&T> {
        if !self.bounds.contains(point) {
            return None;
        }

        // 0,0 -> 0 / 0,0 -> 0
        // -10,-10 -> 0 / 0,0 -> 10 * width + 10
        // -10,0 -> 0 / 0,0 -> 0 * width + 10
        // 10,10 -> 0 / 0,0 -> -10 * width -10
        let offset_y = self.bounds.top * self.bounds.width as isize;
        let offset_x = self.bounds.left;
        let index = (point.y - offset_y) * self.bounds.width as isize + (point.x - offset_x);

        self.cells.get(index as usize)
    }
}

impl<T> fmt::Debug for ReadonlyGrid<T>
where
    T: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Grid")
            .field("bounds", &self.bounds)
            .field("map", &format_args!("{:,>}", self))
            .finish()
    }
}

impl<T> fmt::Display for ReadonlyGrid<T>
where
    T: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut lines = vec![];

        for y in self.bounds.y() {
            let mut line = vec![];
            for x in self.bounds.x() {
                if let Some(val) = self.get((x, y).into()) {
                    line.push(format!("{}", val))
                } else {
                    line.push(" ".to_string())
                }
            }
            lines.push(line);
        }

        let cell_width = lines
            .iter()
            .map(|line| line.iter().map(|v| v.chars().count()).max().unwrap_or(0))
            .max()
            .unwrap_or(0);

        let fill = f.fill().to_string();
        let formatted_lines: Vec<_> = lines
            .iter()
            .map(|line| {
                let formatted_line: Vec<_> = line
                    .iter()
                    .map(|v| " ".repeat(cell_width - v.chars().count()) + v)
                    .collect();
                formatted_line.join(if f.align().is_some() {
                    fill.as_str()
                } else {
                    ""
                })
            })
            .collect();

        write!(f, "{}", formatted_lines.join("\n"))
    }
}

impl<T> FromStr for ReadonlyGrid<T>
where
    T: FromStr + Clone + Default,
{
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        let parse_result = s
            .lines()
            .filter(|l| !l.is_empty())
            .map(|l| {
                l.chars()
                    .map(|c| {
                        String::from(c).parse::<T>().map_err(|_| {
                            anyhow!("Could not parse '{}' to {}", c, std::any::type_name::<T>())
                        })
                    })
                    .collect::<Result<Vec<_>>>()
            })
            .collect::<Result<Vec<_>>>()?;

        ReadonlyGrid::from_vec(parse_result)
    }
}

#[cfg(test)]
mod readonly_grid_tests {
    use super::*;
    use crate::util::geometry::p;

    const EXAMPLE_GRID_INPUT: &str = "\
        2199943210\n\
        3987894921\n\
        9856789892\n\
        8767896789\n\
        9899965678\
    ";

    fn get_example_grid() -> ReadonlyGrid<usize> {
        ReadonlyGrid::from_array([
            [2, 1, 9, 9, 9, 4, 3, 2, 1, 0],
            [3, 9, 8, 7, 8, 9, 4, 9, 2, 1],
            [9, 8, 5, 6, 7, 8, 9, 8, 9, 2],
            [8, 7, 6, 7, 8, 9, 6, 7, 8, 9],
            [9, 8, 9, 9, 9, 6, 5, 6, 7, 8],
        ])
    }

    #[test]
    fn test_grid_debug() {
        assert_eq!(
            format!("{:?}", get_example_grid()),
            "Grid { \
                       bounds: Bounds { top: 0, left: 0, width: 10, height: 5 }, \
                       map: 2,1,9,9,9,4,3,2,1,0\n\
                            3,9,8,7,8,9,4,9,2,1\n\
                            9,8,5,6,7,8,9,8,9,2\n\
                            8,7,6,7,8,9,6,7,8,9\n\
                            9,8,9,9,9,6,5,6,7,8 \
                   }"
        );
    }

    #[test]
    fn test_grid_format() {
        assert_eq!(format!("{}", get_example_grid()), EXAMPLE_GRID_INPUT);
        assert_eq!(
            format!("{:|^}", get_example_grid()),
            "\
            2|1|9|9|9|4|3|2|1|0\n\
            3|9|8|7|8|9|4|9|2|1\n\
            9|8|5|6|7|8|9|8|9|2\n\
            8|7|6|7|8|9|6|7|8|9\n\
            9|8|9|9|9|6|5|6|7|8"
        );
    }

    #[test]
    fn test_grid_from_str() {
        assert_eq!(
            EXAMPLE_GRID_INPUT.parse::<ReadonlyGrid<usize>>().unwrap(),
            get_example_grid()
        );
    }

    #[test]
    fn test_grid_get() {
        let grid = get_example_grid();

        assert_eq!(grid.get(p((0, 0))), Some(&2));
        assert_eq!(grid.get(p((1, 0))), Some(&1));
        assert_eq!(grid.get(p((1, 1))), Some(&9));
        assert_eq!(grid.get(p((-1, -1))), None);
        assert_eq!(grid.get(p((11, 0))), None);
    }
}
