use crate::util::number;
use anyhow::{Error, Result, bail};
use num_traits::{Zero, abs};
use std::cmp::Ordering;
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

    pub fn contains(&self, pixel: Point) -> bool {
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
        assert!(!bounds.contains((0, 0).into()));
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
        assert!(bounds.contains((2, 1).into()));
        assert!(bounds.contains((6, 4).into()));
        assert!(bounds.contains((4, 3).into()));
        assert!(!bounds.contains((1, 1).into()));
        assert!(!bounds.contains((7, 1).into()));
        assert!(!bounds.contains((2, 0).into()));
        assert!(!bounds.contains((2, 5).into()));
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
