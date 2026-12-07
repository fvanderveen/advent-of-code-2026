use crate::util::number;
use anyhow::{Error, Result, anyhow, bail, ensure};
use num_traits::{Zero, abs};
use std::cmp::Ordering;
use std::collections::HashMap;
use std::hash::Hash;
use std::ops::{Add, RangeInclusive, Sub};
use std::str::FromStr;
use std::{cmp, fmt};

#[derive(Copy, Clone, Eq, PartialEq, Debug, Hash, Default)]
pub struct Point {
    pub x: isize,
    pub y: isize,
}

pub fn p(v: impl Into<Point>) -> Point {
    v.into()
}

impl Point {
    pub fn get_points_around(&self, directions: Directions) -> Vec<Point> {
        let mut points = vec![];
        if directions.intersects(Directions::TopLeft) {
            points.push((self.x - 1, self.y - 1).into())
        }
        if directions.intersects(Directions::Top) {
            points.push((self.x, self.y - 1).into())
        }
        if directions.intersects(Directions::TopRight) {
            points.push((self.x + 1, self.y - 1).into())
        }
        if directions.intersects(Directions::Right) {
            points.push((self.x + 1, self.y).into())
        }
        if directions.intersects(Directions::BottomRight) {
            points.push((self.x + 1, self.y + 1).into())
        }
        if directions.intersects(Directions::Bottom) {
            points.push((self.x, self.y + 1).into())
        }
        if directions.intersects(Directions::BottomLeft) {
            points.push((self.x - 1, self.y + 1).into())
        }
        if directions.intersects(Directions::Left) {
            points.push((self.x - 1, self.y).into())
        }

        points
    }

    pub fn manhattan_distance(&self, other: &Point) -> isize {
        abs(self.x - other.x) + abs(self.y - other.y)
    }

    pub fn get_points_within_manhattan_distance(&self, distance: usize) -> Vec<Point> {
        let idistance = distance as isize;
        let rx = (self.x - idistance)..=(self.x + idistance);
        let ry = (self.y - idistance)..=(self.y + idistance);

        ry.flat_map(|y| rx.clone().map(move |x| (x, y).into()))
            .filter(|p| self.manhattan_distance(p) <= idistance)
            .collect()
    }

    pub fn translate_in_direction(&self, directions: &Directions, amount: usize) -> Self {
        match directions {
            Directions::Top => *self - (0isize, amount as isize),
            Directions::Left => *self - (amount as isize, 0isize),
            Directions::Bottom => *self + (0isize, amount as isize),
            Directions::Right => *self + (amount as isize, 0isize),
            _ => *self,
        }
    }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({},{})", self.x, self.y)
    }
}

impl From<(isize, isize)> for Point {
    fn from(p: (isize, isize)) -> Self {
        Point { x: p.0, y: p.1 }
    }
}

impl TryFrom<(usize, usize)> for Point {
    type Error = Error;

    fn try_from(value: (usize, usize)) -> Result<Self> {
        let x: isize = isize::try_from(value.0)?;
        let y: isize = isize::try_from(value.1)?;
        Ok(Point { x, y })
    }
}

impl FromStr for Point {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        let parts = s
            .split(",")
            .map(|p| number::parse_isize(p.trim()))
            .collect::<Result<Vec<_>>>()?;

        match parts.len() {
            2 => Ok((parts[0], parts[1]).into()),
            _ => bail!("Invalid str format for Point '{}', expected 'x,y'", s),
        }
    }
}

impl Ord for Point {
    fn cmp(&self, other: &Self) -> Ordering {
        self.y.cmp(&other.y).then_with(|| self.x.cmp(&other.x))
    }
}

impl PartialOrd for Point {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Add<&Point> for Point {
    type Output = Point;

    fn add(self, rhs: &Point) -> Self::Output {
        Point {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Add<Point> for Point {
    type Output = Point;

    fn add(self, rhs: Point) -> Self::Output {
        self + &rhs
    }
}

impl Add<(isize, isize)> for Point {
    type Output = Point;

    fn add(self, rhs: (isize, isize)) -> Self::Output {
        self + Point::from(rhs)
    }
}

impl Add<Point> for Vec<Point> {
    type Output = Vec<Point>;

    fn add(self, rhs: Point) -> Self::Output {
        self.iter().map(|p| rhs + p).collect()
    }
}

impl Sub<&Point> for Point {
    type Output = Point;

    fn sub(self, rhs: &Point) -> Self::Output {
        Point {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl Sub<Point> for Point {
    type Output = Point;

    fn sub(self, rhs: Point) -> Self::Output {
        self - &rhs
    }
}

impl Sub<(isize, isize)> for Point {
    type Output = Point;

    fn sub(self, rhs: (isize, isize)) -> Self::Output {
        self - Point::from(rhs)
    }
}

impl Sub<Point> for Vec<Point> {
    type Output = Vec<Point>;

    fn sub(self, rhs: Point) -> Self::Output {
        self.iter().map(|&p| p - rhs).collect()
    }
}

#[cfg(test)]
mod point_tests {
    use crate::util::geometry::{Directions, Point};

    #[test]
    fn test_p() {
        assert_eq!(super::p((3, -4)), Point { x: 3, y: -4 });
    }

    #[test]
    fn test_try_from_usize_tuple() {
        assert_eq!(
            Point::try_from((3usize, 5usize)).unwrap(),
            Point { x: 3, y: 5 }
        );
        assert!(Point::try_from((usize::MAX, 0usize)).is_err());
        assert!(Point::try_from((0usize, usize::MAX)).is_err());
    }

    #[test]
    fn test_from_str_with_whitespace() {
        assert_eq!(" 3 , -5 ".parse::<Point>().unwrap(), Point { x: 3, y: -5 });
    }

    #[test]
    fn test_from_str_errors() {
        assert!("".parse::<Point>().is_err());
        assert!("3".parse::<Point>().is_err());
        assert!("3,4,5".parse::<Point>().is_err());
        assert!("3,a".parse::<Point>().is_err());
        assert!("3;4".parse::<Point>().is_err());
    }

    #[test]
    fn test_add() {
        let a = Point { x: 1, y: 2 };
        let b = Point { x: 10, y: -20 };
        assert_eq!(a + b, Point { x: 11, y: -18 });
        assert_eq!(a + &b, Point { x: 11, y: -18 });
        assert_eq!(a + (5, 5), Point { x: 6, y: 7 });
    }

    #[test]
    fn test_sub() {
        let a = Point { x: 1, y: 2 };
        let b = Point { x: 10, y: -20 };
        assert_eq!(a - b, Point { x: -9, y: 22 });
        assert_eq!(a - &b, Point { x: -9, y: 22 });
        assert_eq!(a - (5, 5), Point { x: -4, y: -3 });
    }

    #[test]
    fn test_vec_add_and_sub() {
        let points: Vec<Point> = vec![(0, 0).into(), (1, 2).into()];
        assert_eq!(
            points.clone() + Point { x: 10, y: 20 },
            vec![(10, 20).into(), (11, 22).into()]
        );
        assert_eq!(
            points - Point { x: 10, y: 20 },
            vec![(-10, -20).into(), (-9, -18).into()]
        );
    }

    #[test]
    fn test_translate_in_direction() {
        let point = Point { x: 5, y: 5 };
        assert_eq!(
            point.translate_in_direction(&Directions::Top, 2),
            (5, 3).into()
        );
        assert_eq!(
            point.translate_in_direction(&Directions::Bottom, 2),
            (5, 7).into()
        );
        assert_eq!(
            point.translate_in_direction(&Directions::Left, 2),
            (3, 5).into()
        );
        assert_eq!(
            point.translate_in_direction(&Directions::Right, 2),
            (7, 5).into()
        );
        assert_eq!(point.translate_in_direction(&Directions::Right, 0), point);
        // Non-cardinal directions are a no-op
        assert_eq!(point.translate_in_direction(&Directions::TopLeft, 2), point);
        assert_eq!(point.translate_in_direction(&Directions::All, 2), point);
    }

    #[test]
    fn test_get_points_around_all_and_single() {
        assert_eq!(
            Point::from((0, 0)).get_points_around(Directions::All),
            vec![
                (-1, -1).into(),
                (0, -1).into(),
                (1, -1).into(),
                (1, 0).into(),
                (1, 1).into(),
                (0, 1).into(),
                (-1, 1).into(),
                (-1, 0).into(),
            ]
        );
        assert_eq!(
            Point::from((0, 0)).get_points_around(Directions::BottomLeft),
            vec![(-1, 1).into()]
        );
        assert_eq!(
            Point::from((0, 0)).get_points_around(Directions::TopAll),
            vec![(-1, -1).into(), (0, -1).into(), (1, -1).into()]
        );
    }

    #[test]
    fn test_get_points_within_manhattan_distance_zero() {
        let point = Point { x: -3, y: 4 };
        assert_eq!(point.get_points_within_manhattan_distance(0), vec![point]);
        assert_eq!(point.get_points_within_manhattan_distance(1).len(), 5);
        assert_eq!(point.get_points_within_manhattan_distance(3).len(), 25);
    }

    #[test]
    fn test_directions_intersects() {
        assert!(Directions::Top.intersects(Directions::Top));
        assert!(Directions::Top.intersects(Directions::Vertical));
        assert!(Directions::Vertical.intersects(Directions::Bottom));
        assert!(!Directions::Top.intersects(Directions::Horizontal));
        assert!(!Directions::Diagonal.intersects(Directions::NonDiagonal));
        assert!(Directions::TlBr.intersects(Directions::TopLeft));
        assert!(!Directions::TlBr.intersects(Directions::TopRight));
        assert!(Directions::TrBl.intersects(Directions::BottomLeft));
        assert!(Directions::LeftAll.intersects(Directions::TopLeft));
        assert!(Directions::RightAll.intersects(Directions::Right));
        assert!(Directions::BottomAll.intersects(Directions::BottomRight));
        for d in [
            Directions::Top,
            Directions::Right,
            Directions::Bottom,
            Directions::Left,
            Directions::TopLeft,
            Directions::TopRight,
            Directions::BottomLeft,
            Directions::BottomRight,
        ] {
            assert!(Directions::All.intersects(d));
        }
    }

    #[test]
    fn test_from_str() {
        assert_eq!("3,5".parse::<Point>().unwrap(), (Point { x: 3, y: 5 }));
        assert_eq!("3,-5".parse::<Point>().unwrap(), (Point { x: 3, y: -5 }));
        assert_eq!(
            "422,-2345".parse::<Point>().unwrap(),
            (Point { x: 422, y: -2345 })
        );
    }

    #[test]
    fn test_from() {
        assert_eq!(Point::from((3, 5)), Point { x: 3, y: 5 });
        assert_eq!(Point::from((-42, -10)), Point { x: -42, y: -10 });
    }

    #[test]
    fn test_format() {
        assert_eq!(format!("{}", Point { x: 5, y: -10 }), "(5,-10)");
    }

    #[test]
    fn test_ord() {
        let mut points = vec![
            Point { x: 12, y: 1 },
            Point { x: 2, y: 5 },
            Point { x: 4, y: 3 },
            Point { x: 1, y: 1 },
            Point { x: 5, y: 3 },
        ];
        points.sort();
        assert_eq!(
            points,
            vec![
                Point { x: 1, y: 1 },
                Point { x: 12, y: 1 },
                Point { x: 4, y: 3 },
                Point { x: 5, y: 3 },
                Point { x: 2, y: 5 },
            ]
        );
    }

    #[test]
    fn test_get_points_around() {
        assert_eq!(
            Point::from((3, 2)).get_points_around(Directions::NonDiagonal),
            vec![(3, 1).into(), (4, 2).into(), (3, 3).into(), (2, 2).into()]
        );
        assert_eq!(
            Point::from((3, 2)).get_points_around(Directions::Diagonal),
            vec![(2, 1).into(), (4, 1).into(), (4, 3).into(), (2, 3).into()]
        );
    }

    #[test]
    fn test_manhattan_distance() {
        let point_a = Point { x: 1, y: 2 };
        let point_b = Point { x: 13, y: 4 };
        assert_eq!(point_a.manhattan_distance(&point_b), 14);
        assert_eq!(point_b.manhattan_distance(&point_a), 14);
    }

    #[test]
    fn test_get_points_within_manhattan_distance() {
        let point = Point { x: 10, y: 10 };
        let result = point.get_points_within_manhattan_distance(2);

        assert_eq!(
            result,
            vec![
                Point { x: 10, y: 8 },
                Point { x: 9, y: 9 },
                Point { x: 10, y: 9 },
                Point { x: 11, y: 9 },
                Point { x: 8, y: 10 },
                Point { x: 9, y: 10 },
                Point { x: 10, y: 10 },
                Point { x: 11, y: 10 },
                Point { x: 12, y: 10 },
                Point { x: 9, y: 11 },
                Point { x: 10, y: 11 },
                Point { x: 11, y: 11 },
                Point { x: 10, y: 12 },
            ]
        )
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug, Default, Hash)]
pub struct Point3D {
    pub x: isize,
    pub y: isize,
    pub z: isize,
}

impl fmt::Display for Point3D {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({},{},{})", self.x, self.y, self.z)
    }
}

impl From<(isize, isize, isize)> for Point3D {
    fn from((x, y, z): (isize, isize, isize)) -> Self {
        Self { x, y, z }
    }
}

impl From<Point> for Point3D {
    fn from(p: Point) -> Self {
        Self {
            x: p.x,
            y: p.y,
            ..Self::default()
        }
    }
}

impl FromStr for Point3D {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        let points = s
            .split(",")
            .map(|p| number::parse_isize(p.trim()))
            .collect::<Result<Vec<isize>>>()?;
        if points.len() != 3 {
            bail!("Expected three coordinates, but got {}", points.len())
        } else {
            Ok(Point3D {
                x: points[0],
                y: points[1],
                z: points[2],
            })
        }
    }
}

impl PartialOrd<Self> for Point3D {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Point3D {
    fn cmp(&self, other: &Self) -> Ordering {
        self.x
            .cmp(&other.x)
            .then_with(|| self.y.cmp(&other.y))
            .then_with(|| self.z.cmp(&other.z))
    }
}

impl Point3D {
    pub fn distance(&self, other: &Self) -> Self {
        Point3D {
            x: (other.x - self.x).abs(),
            y: (other.y - self.y).abs(),
            z: (other.z - self.z).abs(),
        }
    }

    pub fn manhattan_distance(&self, other: &Self) -> usize {
        let Point3D { x, y, z } = self.distance(other);

        (x + y + z) as usize
    }

    pub fn euclidean_distance(&self, other: &Self) -> f64 {
        // Double pythagorean calc; getting the length on the X,Y; and using that to get the length from that line with Z
        // XY² = X² + Y²
        // XZ² = XY² + Z² = X² + Y² + Z²

        let Point3D { x, y, z } = self.distance(other);
        let squared = x * x + y * y + z * z;

        (squared as f64).sqrt()
    }

    pub fn translate(&self, other: &Self) -> Self {
        Point3D {
            x: self.x + other.x,
            y: self.y + other.y,
            z: self.z + other.z,
        }
    }

    pub fn get_points_around(&self) -> Vec<Point3D> {
        let mut points = vec![];

        for z in -1..=1 {
            for y in -1..=1 {
                for x in -1..=1 {
                    if x == 0 && y == 0 && z == 0 {
                        continue;
                    }
                    points.push((self.x + x, self.y + y, self.z + z).into());
                }
            }
        }

        points
    }
}

#[cfg(test)]
mod point3d_tests {
    use crate::util::geometry::{Point, Point3D};

    const fn p3(x: isize, y: isize, z: isize) -> Point3D {
        Point3D { x, y, z }
    }

    #[test]
    fn test_from_str_errors() {
        assert!("1,2".parse::<Point3D>().is_err());
        assert!("1,2,3,4".parse::<Point3D>().is_err());
        assert!("1,b,3".parse::<Point3D>().is_err());
        assert!("".parse::<Point3D>().is_err());
    }

    #[test]
    fn test_ord() {
        let mut points = vec![p3(1, 2, 3), p3(0, 5, 5), p3(1, 2, 1), p3(1, 0, 9)];
        points.sort();
        assert_eq!(
            points,
            vec![p3(0, 5, 5), p3(1, 0, 9), p3(1, 2, 1), p3(1, 2, 3)]
        );
    }

    #[test]
    fn test_distance() {
        assert_eq!(p3(1, 5, -3).distance(&p3(4, 2, 3)), p3(3, 3, 6));
        assert_eq!(p3(4, 2, 3).distance(&p3(1, 5, -3)), p3(3, 3, 6));
    }

    #[test]
    fn test_euclidean_distance() {
        assert_eq!(p3(0, 0, 0).euclidean_distance(&p3(2, 3, 6)), 7f64);
        assert_eq!(p3(1, 1, 1).euclidean_distance(&p3(1, 1, 1)), 0f64);
        assert_eq!(p3(-1, 0, 0).euclidean_distance(&p3(2, 4, 0)), 5f64);
    }

    #[test]
    fn test_translate() {
        assert_eq!(p3(1, 2, 3).translate(&p3(-1, 10, 0)), p3(0, 12, 3));
    }

    #[test]
    fn test_get_points_around() {
        let center = p3(5, -5, 0);
        let around = center.get_points_around();
        assert_eq!(around.len(), 26);
        assert!(!around.contains(&center));
        assert!(around.iter().all(|p| {
            let d = center.distance(p);
            d.x <= 1 && d.y <= 1 && d.z <= 1
        }));
        assert_eq!(around[0], p3(4, -6, -1));
        assert_eq!(around[25], p3(6, -4, 1));
    }

    #[test]
    fn test_from_str() {
        assert_eq!(
            "3,5,2".parse::<Point3D>().unwrap(),
            (Point3D { x: 3, y: 5, z: 2 })
        );
        assert_eq!(
            "3,-5,0".parse::<Point3D>().unwrap(),
            (Point3D { x: 3, y: -5, z: 0 })
        );
        assert_eq!(
            "422,-2345,-99".parse::<Point3D>().unwrap(),
            (Point3D {
                x: 422,
                y: -2345,
                z: -99
            })
        );
    }

    #[test]
    fn test_from() {
        assert_eq!(Point3D::from((3, 5, 42)), Point3D { x: 3, y: 5, z: 42 });
        assert_eq!(
            Point3D::from((-42, -10, -211)),
            Point3D {
                x: -42,
                y: -10,
                z: -211
            }
        );
        assert_eq!(
            Point3D::from(Point { x: 10, y: -20 }),
            Point3D {
                x: 10,
                y: -20,
                z: 0
            }
        );
    }

    #[test]
    fn test_format() {
        assert_eq!(
            format!(
                "{}",
                Point3D {
                    x: 5,
                    y: -10,
                    z: 20
                }
            ),
            "(5,-10,20)"
        );
    }

    #[test]
    fn test_manhattan_distance() {
        assert_eq!(
            Point3D {
                x: 1105,
                y: -1205,
                z: 1229
            }
            .manhattan_distance(&Point3D {
                x: -92,
                y: -2380,
                z: -20
            }),
            3621
        );
        assert_eq!(
            Point3D {
                x: -92,
                y: -2380,
                z: -20
            }
            .manhattan_distance(&Point3D {
                x: 1105,
                y: -1205,
                z: 1229
            }),
            3621
        );
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct Line {
    pub start: Point,
    pub end: Point,
}

impl Line {
    fn width(&self) -> usize {
        let x1 = self.start.x;
        let x2 = self.end.x;

        (x1 - x2).unsigned_abs()
    }

    fn height(&self) -> usize {
        let y1 = self.start.y;
        let y2 = self.end.y;

        (y1 - y2).unsigned_abs()
    }

    fn dx(&self) -> isize {
        let x1 = self.start.x;
        let x2 = self.end.x;

        if x1 == x2 {
            0
        } else if x2 > x1 {
            1
        } else {
            -1
        }
    }

    fn dy(&self) -> isize {
        let y1 = self.start.y;
        let y2 = self.end.y;

        if y1 == y2 {
            0
        } else if y2 > y1 {
            1
        } else {
            -1
        }
    }

    fn x(&self, t: usize) -> isize {
        let step: isize = (t as isize) * self.dx();
        self.start.x + step
    }

    fn y(&self, t: usize) -> isize {
        let step: isize = (t as isize) * self.dy();
        self.start.y + step
    }

    pub fn get_points(&self) -> Vec<Point> {
        let mut points: Vec<Point> = vec![];

        let width = self.width();
        let height = self.height();

        // Given the puzzle, the lines seem to be either horizontal, vertical, or 45deg.
        // We'll panic for any other case for now.
        if width != 0 && height != 0 && width != height {
            panic!("Cannot get points for line {:?}", self);
        }

        let steps = cmp::max(width, height);
        for i in 0..steps + 1 {
            points.push((self.x(i), self.y(i)).into());
        }

        points
    }

    pub fn intersection(&self, other: &Self) -> Option<(f64, f64)> {
        let (x1, y1) = (self.start.x as f64, self.start.y as f64);
        let (x2, y2) = (self.end.x as f64, self.end.y as f64);
        let (x3, y3) = (other.start.x as f64, other.start.y as f64);
        let (x4, y4) = (other.end.x as f64, other.end.y as f64);

        let denominator = ((x1 - x2) * (y3 - y4)) - ((y1 - y2) * (x3 - x4));
        if denominator.is_zero() {
            None
        } else {
            let num_x =
                (((x1 * y2) - (y1 * x2)) * (x3 - x4)) - ((x1 - x2) * ((x3 * y4) - (y3 * x4)));
            let num_y =
                (((x1 * y2) - (y1 * x2)) * (y3 - y4)) - ((y1 - y2) * ((x3 * y4) - (y3 * x4)));
            Some((num_x / denominator, num_y / denominator))
        }
    }
}

#[cfg(test)]
mod line_tests {
    use crate::util::geometry::{Line, Point};

    const fn point(x: isize, y: isize) -> Point {
        Point { x, y }
    }

    const fn line(x1: isize, y1: isize, x2: isize, y2: isize) -> Line {
        Line {
            start: point(x1, y1),
            end: point(x2, y2),
        }
    }

    #[test]
    fn test_get_points() {
        assert_eq!(
            line(12, 0, 12, 6).get_points(),
            vec![
                point(12, 0),
                point(12, 1),
                point(12, 2),
                point(12, 3),
                point(12, 4),
                point(12, 5),
                point(12, 6)
            ]
        );
        assert_eq!(
            line(2, 2, 4, 4).get_points(),
            vec![point(2, 2), point(3, 3), point(4, 4)]
        );
        assert_eq!(
            line(4, 0, 2, 0).get_points(),
            vec![point(4, 0), point(3, 0), point(2, 0)]
        );
    }

    #[test]
    fn test_intersection() {
        let a = line(19, 13, 17, 14);
        let b = line(18, 19, 17, 18);
        assert_eq!(
            a.intersection(&b),
            Some((14f64 + (1f64 / 3f64), 15f64 + (1f64 / 3f64)))
        );
        let b = line(20, 25, 18, 23);
        assert_eq!(
            a.intersection(&b),
            Some((11f64 + (2f64 / 3f64), 16f64 + (2f64 / 3f64)))
        );

        let a = line(18, 19, 17, 18);
        let b = line(12, 31, 11, 29);
        assert_eq!(a.intersection(&b), Some((-6f64, -5f64)));
        let b = line(20, 25, 18, 23);
        assert_eq!(a.intersection(&b), None);
    }

    #[test]
    fn test_get_points_reversed_and_diagonals() {
        assert_eq!(
            line(3, 5, 3, 3).get_points(),
            vec![point(3, 5), point(3, 4), point(3, 3)]
        );
        assert_eq!(
            line(2, 0, 0, 2).get_points(),
            vec![point(2, 0), point(1, 1), point(0, 2)]
        );
        assert_eq!(
            line(0, 0, -2, -2).get_points(),
            vec![point(0, 0), point(-1, -1), point(-2, -2)]
        );
    }

    #[test]
    fn test_get_points_single_point() {
        assert_eq!(line(3, -2, 3, -2).get_points(), vec![point(3, -2)]);
    }

    #[test]
    #[should_panic(expected = "Cannot get points for line")]
    fn test_get_points_non_45_degree_panics() {
        line(0, 0, 2, 1).get_points();
    }

    #[test]
    fn test_intersection_perpendicular() {
        assert_eq!(
            line(0, 0, 4, 0).intersection(&line(2, -2, 2, 2)),
            Some((2f64, 0f64))
        );
        // Infinite lines: the intersection may lie outside both segments
        assert_eq!(
            line(0, 0, 1, 0).intersection(&line(5, 1, 5, 2)),
            Some((5f64, 0f64))
        );
    }

    #[test]
    fn test_intersection_parallel_and_collinear() {
        assert_eq!(line(0, 0, 1, 1).intersection(&line(0, 1, 1, 2)), None);
        assert_eq!(line(0, 0, 1, 1).intersection(&line(2, 2, 3, 3)), None);
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Default)]
pub struct Bounds {
    pub top: isize,
    pub left: isize,
    pub width: usize,
    pub height: usize,
}

#[allow(unused)]
impl Bounds {
    pub fn from_tlbr(top: isize, left: isize, bottom: isize, right: isize) -> Self {
        Self {
            top,
            left,
            width: (right - left).max(0) as usize + 1,
            height: (bottom - top).max(0) as usize + 1,
        }
    }

    pub fn try_from_tlbr(top: usize, left: usize, bottom: usize, right: usize) -> Result<Self> {
        Ok(Self::from_tlbr(
            top.try_into()?,
            left.try_into()?,
            bottom.try_into()?,
            right.try_into()?,
        ))
    }

    pub fn from_size(width: usize, height: usize) -> Self {
        Self {
            top: 0,
            left: 0,
            width,
            height,
        }
    }

    pub fn grow(&mut self, by: isize) {
        let new_width = self.width as isize + 2 * by;
        let new_height = self.height as isize + 2 * by;

        if new_width <= 0 || new_height <= 0 {
            panic!(
                "Cannot shrink by {}, as the bounds ({:?}) are not that large",
                by, self
            );
        }

        self.top -= by;
        self.left -= by;
        self.width = new_width as usize;
        self.height = new_height as usize;
    }

    pub fn y(&self) -> RangeInclusive<isize> {
        self.top..=self.bottom()
    }

    pub fn x(&self) -> RangeInclusive<isize> {
        self.left..=self.right()
    }

    pub fn right(&self) -> isize {
        self.left + self.width as isize - 1
    }
    pub fn bottom(&self) -> isize {
        self.top + self.height as isize - 1
    }

    pub fn top_left(&self) -> Point {
        (self.left, self.top).into()
    }
    pub fn top_right(&self) -> Point {
        (self.right(), self.top).into()
    }
    pub fn bottom_left(&self) -> Point {
        (self.left, self.bottom()).into()
    }
    pub fn bottom_right(&self) -> Point {
        (self.right(), self.bottom()).into()
    }

    pub fn contains(&self, pixel: &Point) -> bool {
        self.x().contains(&pixel.x) && self.y().contains(&pixel.y)
    }

    pub fn points(&self) -> Vec<Point> {
        let mut points = vec![];

        for y in self.y() {
            for x in self.x() {
                points.push((x, y).into());
            }
        }

        points
    }
}

#[cfg(test)]
mod bounds_tests {
    use crate::util::geometry::{Bounds, Point};

    fn b(top: isize, left: isize, width: usize, height: usize) -> Bounds {
        Bounds {
            top,
            left,
            width,
            height,
        }
    }

    #[test]
    fn test_from_tlbr() {
        assert_eq!(Bounds::from_tlbr(1, 2, 4, 6), b(1, 2, 5, 4));
        assert_eq!(Bounds::from_tlbr(-3, -3, -3, -3), b(-3, -3, 1, 1));
        // Inverted coordinates clamp to a single cell
        assert_eq!(Bounds::from_tlbr(5, 5, 0, 0), b(5, 5, 1, 1));
    }

    #[test]
    fn test_try_from_tlbr() {
        assert_eq!(Bounds::try_from_tlbr(1, 2, 4, 6).unwrap(), b(1, 2, 5, 4));
        assert!(Bounds::try_from_tlbr(usize::MAX, 0, 0, 0).is_err());
        assert!(Bounds::try_from_tlbr(0, 0, 0, usize::MAX).is_err());
    }

    #[test]
    fn test_from_size() {
        assert_eq!(Bounds::from_size(3, 2), b(0, 0, 3, 2));
    }

    #[test]
    fn test_edges_and_ranges() {
        let bounds = b(1, 2, 5, 4);
        assert_eq!(bounds.right(), 6);
        assert_eq!(bounds.bottom(), 4);
        assert_eq!(bounds.x(), 2..=6);
        assert_eq!(bounds.y(), 1..=4);
    }

    #[test]
    fn test_empty_bounds_ranges_are_empty() {
        let bounds = Bounds::default();
        assert!(bounds.x().is_empty());
        assert!(bounds.y().is_empty());
        assert_eq!(bounds.points(), vec![]);
        assert!(!bounds.contains(&(0, 0).into()));
    }

    #[test]
    fn test_corners() {
        let bounds = b(1, 2, 5, 4);
        assert_eq!(bounds.top_left(), Point::from((2, 1)));
        assert_eq!(bounds.top_right(), Point::from((6, 1)));
        assert_eq!(bounds.bottom_left(), Point::from((2, 4)));
        assert_eq!(bounds.bottom_right(), Point::from((6, 4)));
    }

    #[test]
    fn test_contains() {
        let bounds = b(1, 2, 5, 4);
        assert!(bounds.contains(&(2, 1).into()));
        assert!(bounds.contains(&(6, 4).into()));
        assert!(bounds.contains(&(4, 3).into()));
        assert!(!bounds.contains(&(1, 1).into()));
        assert!(!bounds.contains(&(7, 1).into()));
        assert!(!bounds.contains(&(2, 0).into()));
        assert!(!bounds.contains(&(2, 5).into()));
    }

    #[test]
    fn test_points_row_major() {
        assert_eq!(
            b(-1, 3, 2, 2).points(),
            vec![
                Point::from((3, -1)),
                (4, -1).into(),
                (3, 0).into(),
                (4, 0).into()
            ]
        );
    }

    #[test]
    fn test_grow() {
        let mut bounds = b(0, 0, 3, 2);
        bounds.grow(1);
        assert_eq!(bounds, b(-1, -1, 5, 4));
        bounds.grow(-1);
        assert_eq!(bounds, b(0, 0, 3, 2));
        bounds.grow(0);
        assert_eq!(bounds, b(0, 0, 3, 2));

        let mut bounds = b(0, 0, 5, 3);
        bounds.grow(-1);
        assert_eq!(bounds, b(1, 1, 3, 1));
    }

    #[test]
    #[should_panic(expected = "Cannot shrink by")]
    fn test_grow_shrinking_too_far_panics() {
        let mut bounds = b(0, 0, 3, 2);
        bounds.grow(-1);
    }
}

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

#[repr(u8)]
#[derive(Eq, PartialEq, Clone, Copy, Debug, Hash)]
pub enum Directions {
    Top = 1,
    Right = 2,
    Bottom = 4,
    Left = 8,
    TopLeft = 16,
    TopRight = 32,
    BottomLeft = 64,
    BottomRight = 128,
    TlBr = Directions::TopLeft as u8 | Directions::BottomRight as u8,
    TrBl = Directions::TopRight as u8 | Directions::BottomLeft as u8,
    TopAll = Directions::TopLeft as u8 | Directions::Top as u8 | Directions::TopRight as u8,
    BottomAll =
        Directions::BottomLeft as u8 | Directions::Bottom as u8 | Directions::BottomRight as u8,
    LeftAll = Directions::TopLeft as u8 | Directions::Left as u8 | Directions::BottomLeft as u8,
    RightAll = Directions::TopRight as u8 | Directions::Right as u8 | Directions::BottomRight as u8,
    Diagonal = Directions::TopLeft as u8
        | Directions::TopRight as u8
        | Directions::BottomLeft as u8
        | Directions::BottomRight as u8,
    Horizontal = Directions::Left as u8 | Directions::Right as u8,
    Vertical = Directions::Top as u8 | Directions::Bottom as u8,
    NonDiagonal = Directions::Horizontal as u8 | Directions::Vertical as u8,
    All = Directions::NonDiagonal as u8 | Directions::Diagonal as u8,
}

impl Directions {
    pub fn intersects(self, value: Directions) -> bool {
        (self as u8 & value as u8) != 0
    }
}

#[allow(unused)]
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

        if self.bounds.contains(&p) {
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

    pub fn get_adjacent(&self, p: &Point, directions: Directions) -> Vec<T> {
        self.get_adjacent_points(p, directions)
            .iter()
            .filter_map(|p| self.get(p))
            .collect()
    }

    pub fn get_adjacent_points(&self, p: &Point, directions: Directions) -> Vec<Point> {
        p.get_points_around(directions)
            .into_iter()
            .filter(|p| self.bounds.contains(p))
            .collect()
    }

    pub fn get_adjacent_entries(&self, p: &Point, directions: Directions) -> Vec<(Point, T)> {
        self.get_adjacent_points(p, directions)
            .into_iter()
            .filter_map(|p| self.get(&p).map(|i| (p, i)))
            .collect()
    }

    pub fn get_in_direction(&self, p: &Point, direction: Directions) -> Vec<T> {
        self.get_points_in_direction(p, direction)
            .iter()
            .filter_map(|p| self.get(p))
            .collect()
    }

    pub fn get_points_in_direction(&self, &p: &Point, direction: Directions) -> Vec<Point> {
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
                    let next = self.get_adjacent_points(&current, direction);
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

        Grid::try_from(parse_result)
    }
}

impl<T> TryFrom<Vec<Vec<T>>> for Grid<T>
where
    T: Clone + Default,
{
    type Error = Error;

    fn try_from(data: Vec<Vec<T>>) -> Result<Self> {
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
    use crate::util::geometry::{Bounds, Directions, Grid, Point};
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
            grid.get_adjacent(&(0, 0).into(), Directions::NonDiagonal),
            vec![1, 3]
        );
        assert_eq!(
            grid.get_adjacent(&(0, 0).into(), Directions::All),
            vec![1, 9, 3]
        );
        assert_eq!(
            grid.get_adjacent(&(5, 0).into(), Directions::NonDiagonal),
            vec![3, 9, 9]
        );
        assert_eq!(
            grid.get_adjacent(&(5, 3).into(), Directions::NonDiagonal),
            vec![8, 6, 6, 8]
        );
        assert_eq!(
            grid.get_adjacent(&(9, 4).into(), Directions::NonDiagonal),
            vec![9, 7]
        );
    }

    #[test]
    fn test_get_adjacent_points() {
        let grid = get_example_grid();

        assert_eq!(
            grid.get_adjacent_points(&(0, 0).into(), Directions::NonDiagonal),
            vec![(1, 0).into(), (0, 1).into()]
        );
        assert_eq!(
            grid.get_adjacent_points(&(0, 0).into(), Directions::All),
            vec![(1, 0).into(), (1, 1).into(), (0, 1).into()]
        );

        assert_eq!(
            grid.get_adjacent_points(&(5, 3).into(), Directions::NonDiagonal),
            vec![(5, 2).into(), (6, 3).into(), (5, 4).into(), (4, 3).into()]
        );
        assert_eq!(
            grid.get_adjacent_points(&(5, 3).into(), Directions::All),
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
            grid.get_points_in_direction(&(0, 0).into(), Directions::Left),
            vec![]
        );
        assert_eq!(
            grid.get_points_in_direction(&(1, 0).into(), Directions::Left),
            vec![(0, 0).into()]
        );
        assert_eq!(
            grid.get_points_in_direction(&(2, 0).into(), Directions::Left),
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
            grid.get_adjacent_entries(&(0, 0).into(), Directions::NonDiagonal),
            vec![((1, 0).into(), 1), ((0, 1).into(), 3)]
        );
        assert_eq!(
            grid.get_adjacent_entries(&(9, 4).into(), Directions::Diagonal),
            vec![((8, 3).into(), 8)]
        );
    }

    #[test]
    fn test_get_in_direction() {
        let grid = get_example_grid();
        assert_eq!(
            grid.get_in_direction(&(2, 2).into(), Directions::Right),
            vec![6, 7, 8, 9, 8, 9, 2]
        );
        assert_eq!(
            grid.get_in_direction(&(2, 2).into(), Directions::Top),
            vec![8, 9]
        );
        assert_eq!(
            grid.get_in_direction(&(2, 2).into(), Directions::BottomRight),
            vec![7, 9]
        );
        assert_eq!(
            grid.get_in_direction(&(2, 2).into(), Directions::TopLeft),
            vec![9, 2]
        );
    }

    #[test]
    fn test_get_points_in_direction_combined_direction_is_empty() {
        let grid = get_example_grid();
        assert_eq!(
            grid.get_points_in_direction(&(2, 2).into(), Directions::Horizontal),
            vec![]
        );
        assert_eq!(
            grid.get_points_in_direction(&(2, 2).into(), Directions::All),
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
