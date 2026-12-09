use crate::util::geometry::{Bounds, Directions, Point};
use anyhow::{Error, anyhow, ensure};
use std::collections::HashMap;
use std::str::FromStr;
use std::{cmp, fmt};

#[derive(Eq, PartialEq, Clone)]
pub struct Grid<T>
where
    T: Clone,
{
    pub bounds: Bounds,
    cells: HashMap<Point, T>,
}

impl<T> Default for Grid<T>
where
    T: Clone + Default,
{
    fn default() -> Self {
        Grid {
            bounds: Bounds::default(),
            cells: HashMap::default(),
        }
    }
}

impl<T> Grid<T>
where
    T: Clone,
{
    pub fn new(cells: HashMap<Point, T>) -> Self {
        if cells.is_empty() {
            return Self::empty();
        }

        let points: Vec<_> = cells.keys().collect();
        let top = points.iter().map(|p| p.y).min().unwrap_or(0);
        let left = points.iter().map(|p| p.x).min().unwrap_or(0);
        let bottom = points.iter().map(|p| p.y).max().unwrap_or(0);
        let right = points.iter().map(|p| p.x).max().unwrap_or(0);

        let bounds = Bounds::from_tlbr(top, left, bottom, right);
        Self { bounds, cells }
    }

    pub fn with_size(bounds: Bounds) -> Self
    where
        T: Default,
    {
        let cells = HashMap::from_iter(bounds.points().into_iter().map(|p| (p, T::default())));
        Self { bounds, cells }
    }

    pub fn empty() -> Self {
        Self {
            bounds: Bounds::default(),
            cells: HashMap::new(),
        }
    }

    pub fn get(&self, p: &Point) -> Option<T> {
        self.cells.get(p).cloned()
    }

    pub fn has(&self, p: &Point) -> bool {
        self.cells.contains_key(p)
    }

    pub fn get_mut(&mut self, p: &Point) -> Option<&mut T> {
        self.cells.get_mut(p)
    }

    pub fn set(&mut self, p: Point, v: T) {
        self.cells.insert(p, v);

        if self.bounds.contains(p) {
            return;
        }

        // If this is the first insertion, make the bounds set to that point; otherwise expand:
        if self.cells.len() == 1 {
            self.bounds = Bounds::from_tlbr(p.y, p.x, p.y, p.x);
        } else {
            let top = cmp::min(self.bounds.top, p.y);
            let left = cmp::min(self.bounds.left, p.x);
            let bottom = cmp::max(self.bounds.bottom(), p.y);
            let right = cmp::max(self.bounds.right(), p.x);
            self.bounds = Bounds::from_tlbr(top, left, bottom, right);
        }
    }

    /// Values in the given row, left to right. Positions without a value are skipped, so for a
    /// sparse grid the result can be shorter than the grid width.
    pub fn get_row(&self, row: isize) -> Vec<T> {
        self.bounds
            .x()
            .filter_map(|x| self.get(&Point::from((x, row))))
            .collect()
    }

    pub fn rows(&self) -> Vec<Vec<T>> {
        self.bounds.y().map(|row| self.get_row(row)).collect()
    }

    /// Values in the given column, top to bottom. Positions without a value are skipped, so for a
    /// sparse grid the result can be shorter than the grid height.
    pub fn get_column(&self, column: isize) -> Vec<T> {
        self.bounds
            .y()
            .filter_map(|y| self.get(&Point::from((column, y))))
            .collect()
    }

    pub fn columns(&self) -> Vec<Vec<T>> {
        self.bounds
            .x()
            .map(|column| self.get_column(column))
            .collect()
    }

    pub fn get_adjacent(&self, p: Point, directions: Directions) -> Vec<T> {
        self.get_adjacent_points(p, directions)
            .iter()
            .filter_map(|p| self.get(p))
            .collect()
    }

    pub fn get_adjacent_points(&self, p: Point, directions: Directions) -> Vec<Point> {
        p.get_points_around(directions)
            .into_iter()
            .filter(|&p| self.bounds.contains(p))
            .collect()
    }

    pub fn get_adjacent_entries(&self, p: Point, directions: Directions) -> Vec<(Point, T)> {
        self.get_adjacent_points(p, directions)
            .into_iter()
            .filter_map(|p| self.get(&p).map(|i| (p, i)))
            .collect()
    }

    pub fn get_in_direction(&self, p: Point, direction: Directions) -> Vec<T> {
        self.get_points_in_direction(p, direction)
            .iter()
            .filter_map(|p| self.get(p))
            .collect()
    }

    pub fn get_points_in_direction(&self, p: Point, direction: Directions) -> Vec<Point> {
        match direction {
            Directions::Top
            | Directions::Right
            | Directions::Bottom
            | Directions::Left
            | Directions::TopRight
            | Directions::TopLeft
            | Directions::BottomRight
            | Directions::BottomLeft => {
                let mut points = vec![];
                let mut current = p;
                loop {
                    let next = self.get_adjacent_points(current, direction);
                    if next.len() != 1 {
                        break;
                    }
                    current = next[0];
                    points.push(current);
                }
                points
            }
            _ => vec![],
        }
    }

    pub fn points(&self) -> Vec<Point> {
        self.bounds.points()
    }

    pub fn values(&self) -> Vec<T> {
        self.points().iter().filter_map(|p| self.get(p)).collect()
    }

    /// All entries, in row-major order (same order as [`Grid::values`]).
    pub fn entries(&self) -> Vec<(Point, T)> {
        let mut entries: Vec<_> = self.cells.iter().map(|(&p, t)| (p, t.clone())).collect();
        entries.sort_by_key(|&(p, _)| p);
        entries
    }
}

impl<T> fmt::Debug for Grid<T>
where
    T: fmt::Display + Clone,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Grid")
            .field("bounds", &self.bounds)
            .field("map", &format_args!("{:,>}", self))
            .finish()
    }
}

impl<T> fmt::Display for Grid<T>
where
    T: fmt::Display + Clone,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut lines = vec![];

        for y in self.bounds.y() {
            let mut line = vec![];
            for x in self.bounds.x() {
                if let Some(val) = self.cells.get(&(x, y).into()) {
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

impl<T> FromStr for Grid<T>
where
    T: FromStr + Clone + Default,
{
    type Err = Error;

    fn from_str(s: &str) -> anyhow::Result<Self> {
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
                    .collect::<anyhow::Result<Vec<_>>>()
            })
            .collect::<anyhow::Result<Vec<_>>>()?;

        Grid::try_from(parse_result)
    }
}

impl<T> TryFrom<Vec<Vec<T>>> for Grid<T>
where
    T: Clone + Default,
{
    type Error = Error;

    fn try_from(data: Vec<Vec<T>>) -> anyhow::Result<Self> {
        let height = data.len();
        let width = data.first().map_or(0, Vec::len);

        let bounds = Bounds {
            top: 0,
            left: 0,
            width,
            height,
        };

        ensure!(
            data.iter().all(|l| l.len() == width),
            "Not all lines in input are the same width"
        );

        if width == 0 {
            return Ok(Grid::empty());
        }

        let mut cells = HashMap::new();

        for (y, row) in data.into_iter().enumerate() {
            for (x, cell) in row.into_iter().enumerate() {
                cells.insert((x, y).try_into()?, cell);
            }
        }

        Ok(Grid { bounds, cells })
    }
}

#[cfg(test)]
mod grid_tests {
    use super::*;
    use crate::util::geometry::{Bounds, Directions, Point};
    use std::collections::HashMap;

    const EXAMPLE_GRID_INPUT: &str = "\
        2199943210\n\
        3987894921\n\
        9856789892\n\
        8767896789\n\
        9899965678\
    ";

    fn get_example_grid() -> Grid<usize> {
        vec![
            vec![2, 1, 9, 9, 9, 4, 3, 2, 1, 0],
            vec![3, 9, 8, 7, 8, 9, 4, 9, 2, 1],
            vec![9, 8, 5, 6, 7, 8, 9, 8, 9, 2],
            vec![8, 7, 6, 7, 8, 9, 6, 7, 8, 9],
            vec![9, 8, 9, 9, 9, 6, 5, 6, 7, 8],
        ]
        .try_into()
        .unwrap()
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
            EXAMPLE_GRID_INPUT.parse::<Grid<usize>>().unwrap(),
            get_example_grid()
        );
    }

    #[test]
    fn test_get_adjacent() {
        let grid = get_example_grid();
        assert_eq!(
            grid.get_adjacent((0, 0).into(), Directions::NonDiagonal),
            vec![1, 3]
        );
        assert_eq!(
            grid.get_adjacent((0, 0).into(), Directions::All),
            vec![1, 9, 3]
        );
        assert_eq!(
            grid.get_adjacent((5, 0).into(), Directions::NonDiagonal),
            vec![3, 9, 9]
        );
        assert_eq!(
            grid.get_adjacent((5, 3).into(), Directions::NonDiagonal),
            vec![8, 6, 6, 8]
        );
        assert_eq!(
            grid.get_adjacent((9, 4).into(), Directions::NonDiagonal),
            vec![9, 7]
        );
    }

    #[test]
    fn test_get_adjacent_points() {
        let grid = get_example_grid();

        assert_eq!(
            grid.get_adjacent_points((0, 0).into(), Directions::NonDiagonal),
            vec![(1, 0).into(), (0, 1).into()]
        );
        assert_eq!(
            grid.get_adjacent_points((0, 0).into(), Directions::All),
            vec![(1, 0).into(), (1, 1).into(), (0, 1).into()]
        );

        assert_eq!(
            grid.get_adjacent_points((5, 3).into(), Directions::NonDiagonal),
            vec![(5, 2).into(), (6, 3).into(), (5, 4).into(), (4, 3).into()]
        );
        assert_eq!(
            grid.get_adjacent_points((5, 3).into(), Directions::All),
            vec![
                (4, 2).into(),
                (5, 2).into(),
                (6, 2).into(),
                (6, 3).into(),
                (6, 4).into(),
                (5, 4).into(),
                (4, 4).into(),
                (4, 3).into()
            ]
        );
    }

    #[test]
    fn test_get_points_in_direction() {
        let grid = get_example_grid();
        assert_eq!(
            grid.get_points_in_direction((0, 0).into(), Directions::Left),
            vec![]
        );
        assert_eq!(
            grid.get_points_in_direction((1, 0).into(), Directions::Left),
            vec![(0, 0).into()]
        );
        assert_eq!(
            grid.get_points_in_direction((2, 0).into(), Directions::Left),
            vec![(1, 0).into(), (0, 0).into()]
        );
    }

    #[test]
    fn test_get_row() {
        assert_eq!(
            get_example_grid().get_row(0),
            vec![2, 1, 9, 9, 9, 4, 3, 2, 1, 0]
        );
        assert_eq!(
            get_example_grid().get_row(3),
            vec![8, 7, 6, 7, 8, 9, 6, 7, 8, 9]
        );
    }

    #[test]
    fn test_get_column() {
        assert_eq!(get_example_grid().get_column(0), vec![2, 3, 9, 8, 9]);
        assert_eq!(get_example_grid().get_column(5), vec![4, 9, 8, 9, 6]);
    }

    #[test]
    fn test_values() {
        let grid: Grid<usize> = vec![vec![1, 2, 3], vec![9, 8, 7], vec![5, 6, 4]]
            .try_into()
            .unwrap();
        assert_eq!(grid.values(), vec![1, 2, 3, 9, 8, 7, 5, 6, 4]);
    }

    #[test]
    fn test_new() {
        let cells = HashMap::from([(Point::from((-1, 2)), 'a'), (Point::from((3, 0)), 'b')]);
        let grid = Grid::new(cells);
        assert_eq!(grid.bounds, Bounds::from_tlbr(0, -1, 2, 3));
        assert_eq!(grid.get(&(-1, 2).into()), Some('a'));
        assert_eq!(grid.get(&(3, 0).into()), Some('b'));
        assert_eq!(grid.get(&(0, 0).into()), None);
    }

    #[test]
    fn test_new_empty() {
        let grid: Grid<char> = Grid::new(HashMap::new());
        assert_eq!(grid.bounds, Bounds::default());
        assert_eq!(grid, Grid::empty());
        assert_eq!(grid.points(), vec![]);
    }

    #[test]
    fn test_with_size() {
        let grid: Grid<usize> = Grid::with_size(Bounds::from_tlbr(-1, -1, 0, 1));
        assert_eq!(grid.values(), vec![0; 6]);
        assert!(grid.has(&(-1, -1).into()));
        assert!(grid.has(&(1, 0).into()));
        assert!(!grid.has(&(2, 0).into()));
    }

    #[test]
    fn test_empty() {
        let grid: Grid<char> = Grid::empty();
        assert_eq!(grid.bounds, Bounds::default());
        assert_eq!(grid.values(), vec![]);
        assert_eq!(grid.entries(), vec![]);
        assert_eq!(format!("{}", grid), "");
    }

    #[test]
    fn test_get_and_has() {
        let grid = get_example_grid();
        assert_eq!(grid.get(&(0, 0).into()), Some(2));
        assert_eq!(grid.get(&(9, 4).into()), Some(8));
        assert_eq!(grid.get(&(10, 0).into()), None);
        assert_eq!(grid.get(&(-1, 0).into()), None);
        assert!(grid.has(&(5, 2).into()));
        assert!(!grid.has(&(5, 5).into()));
    }

    #[test]
    fn test_get_mut() {
        let mut grid = get_example_grid();
        *grid.get_mut(&(1, 1).into()).unwrap() += 100;
        assert_eq!(grid.get(&(1, 1).into()), Some(109));
        assert!(grid.get_mut(&(20, 20).into()).is_none());
    }

    #[test]
    fn test_set_overwrites_without_changing_bounds() {
        let mut grid = get_example_grid();
        let bounds = grid.bounds;
        grid.set((3, 3).into(), 42);
        assert_eq!(grid.get(&(3, 3).into()), Some(42));
        assert_eq!(grid.bounds, bounds);
    }

    #[test]
    fn test_rows_and_columns() {
        let grid: Grid<usize> = vec![vec![1, 2, 3], vec![4, 5, 6]].try_into().unwrap();
        assert_eq!(grid.rows(), vec![vec![1, 2, 3], vec![4, 5, 6]]);
        assert_eq!(grid.columns(), vec![vec![1, 4], vec![2, 5], vec![3, 6]]);
        assert!(grid.get_row(5).is_empty());
        assert!(grid.get_column(-1).is_empty());
    }

    #[test]
    fn test_get_adjacent_entries() {
        let grid = get_example_grid();
        assert_eq!(
            grid.get_adjacent_entries((0, 0).into(), Directions::NonDiagonal),
            vec![((1, 0).into(), 1), ((0, 1).into(), 3)]
        );
        assert_eq!(
            grid.get_adjacent_entries((9, 4).into(), Directions::Diagonal),
            vec![((8, 3).into(), 8)]
        );
    }

    #[test]
    fn test_get_in_direction() {
        let grid = get_example_grid();
        assert_eq!(
            grid.get_in_direction((2, 2).into(), Directions::Right),
            vec![6, 7, 8, 9, 8, 9, 2]
        );
        assert_eq!(
            grid.get_in_direction((2, 2).into(), Directions::Top),
            vec![8, 9]
        );
        assert_eq!(
            grid.get_in_direction((2, 2).into(), Directions::BottomRight),
            vec![7, 9]
        );
        assert_eq!(
            grid.get_in_direction((2, 2).into(), Directions::TopLeft),
            vec![9, 2]
        );
    }

    #[test]
    fn test_get_points_in_direction_combined_direction_is_empty() {
        let grid = get_example_grid();
        assert_eq!(
            grid.get_points_in_direction((2, 2).into(), Directions::Horizontal),
            vec![]
        );
        assert_eq!(
            grid.get_points_in_direction((2, 2).into(), Directions::All),
            vec![]
        );
    }

    #[test]
    fn test_entries() {
        let grid: Grid<usize> = vec![vec![1, 2], vec![3, 4]].try_into().unwrap();
        assert_eq!(
            grid.entries(),
            vec![
                ((0, 0).into(), 1),
                ((1, 0).into(), 2),
                ((0, 1).into(), 3),
                ((1, 1).into(), 4),
            ]
        );
    }

    #[test]
    fn test_entries_row_major_order() {
        let grid = Grid::new(HashMap::from([
            (Point::from((1, 1)), 'd'),
            (Point::from((0, 1)), 'c'),
            (Point::from((1, 0)), 'b'),
            (Point::from((0, 0)), 'a'),
        ]));
        assert_eq!(
            grid.entries(),
            vec![
                ((0, 0).into(), 'a'),
                ((1, 0).into(), 'b'),
                ((0, 1).into(), 'c'),
                ((1, 1).into(), 'd'),
            ]
        );
    }

    #[test]
    fn test_try_from_empty() {
        let grid: Grid<usize> = Vec::<Vec<usize>>::new().try_into().unwrap();
        assert_eq!(grid, Grid::empty());
        let grid: Grid<usize> = vec![vec![], vec![]].try_into().unwrap();
        assert_eq!(grid, Grid::empty());
    }

    #[test]
    fn test_try_from_ragged_rows_fails() {
        let result: anyhow::Result<Grid<usize>> = vec![vec![1, 2], vec![3]].try_into();
        assert!(result.is_err());
    }

    #[test]
    fn test_from_str_chars() {
        let grid: Grid<char> = "#.\n.#\n".parse().unwrap();
        assert_eq!(grid.bounds, Bounds::from_size(2, 2));
        assert_eq!(grid.rows(), vec![vec!['#', '.'], vec!['.', '#']]);
    }

    #[test]
    fn test_from_str_empty() {
        let grid: Grid<usize> = "".parse().unwrap();
        assert_eq!(grid, Grid::default());
        let grid: Grid<usize> = "\n\n".parse().unwrap();
        assert_eq!(grid, Grid::default());
    }

    #[test]
    fn test_from_str_parse_error() {
        let err = "12\n3x".parse::<Grid<usize>>().unwrap_err();
        assert!(format!("{err}").contains("Could not parse 'x'"));
    }

    #[test]
    fn test_from_str_ragged_fails() {
        assert!("123\n12".parse::<Grid<usize>>().is_err());
    }

    #[test]
    fn test_format_pads_wide_cells() {
        let grid: Grid<usize> = vec![vec![1, 100], vec![10, 2]].try_into().unwrap();
        assert_eq!(format!("{}", grid), "  1100\n 10  2");
        assert_eq!(format!("{:,>}", grid), "  1,100\n 10,  2");
    }

    #[test]
    fn test_format_sparse_grid() {
        let mut grid: Grid<char> = Grid::default();
        grid.set((0, 0).into(), 'a');
        grid.set((2, 1).into(), 'b');
        assert_eq!(format!("{}", grid), "a  \n  b");
    }

    #[test]
    fn test_growing_grid() {
        let mut grid: Grid<usize> = Grid::default();
        assert_eq!(
            grid.bounds,
            Bounds {
                top: 0,
                left: 0,
                width: 0,
                height: 0
            }
        );
        assert_eq!(grid.points(), vec![]);

        grid.set((2, 3).into(), 42);
        assert_eq!(
            grid.bounds,
            Bounds {
                top: 3,
                left: 2,
                width: 1,
                height: 1
            }
        );
        assert_eq!(grid.points(), vec![(2, 3).into()]);

        grid.set((1, 2).into(), 22);
        assert_eq!(
            grid.bounds,
            Bounds {
                top: 2,
                left: 1,
                width: 2,
                height: 2
            }
        );
        assert_eq!(
            grid.points(),
            vec![(1, 2).into(), (2, 2).into(), (1, 3).into(), (2, 3).into(),]
        );

        grid.set((-2, -2).into(), 12);
        assert_eq!(
            grid.bounds,
            Bounds {
                top: -2,
                left: -2,
                width: 5,
                height: 6
            }
        );
        assert_eq!(
            grid.points(),
            vec![
                (-2, -2).into(),
                (-1, -2).into(),
                (0, -2).into(),
                (1, -2).into(),
                (2, -2).into(),
                (-2, -1).into(),
                (-1, -1).into(),
                (0, -1).into(),
                (1, -1).into(),
                (2, -1).into(),
                (-2, 0).into(),
                (-1, 0).into(),
                (0, 0).into(),
                (1, 0).into(),
                (2, 0).into(),
                (-2, 1).into(),
                (-1, 1).into(),
                (0, 1).into(),
                (1, 1).into(),
                (2, 1).into(),
                (-2, 2).into(),
                (-1, 2).into(),
                (0, 2).into(),
                (1, 2).into(),
                (2, 2).into(),
                (-2, 3).into(),
                (-1, 3).into(),
                (0, 3).into(),
                (1, 3).into(),
                (2, 3).into(),
            ]
        );
    }
}
