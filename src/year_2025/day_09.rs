#[cfg(test)]
use crate::utils::Day;
#[cfg(test)]
const DAY: Day = crate::utils::Day { year: 2025, day: 9 };

mod utils {
    use std::collections::BinaryHeap;
    use itertools::Itertools;

    use crate::utils::io_utils;

    #[derive(Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Copy)]
    struct Point {
        col: usize,
        row: usize,
    }

    impl Point {
        fn rect_area(&self, other: &Self) -> usize {
            (self.col.abs_diff(other.col) + 1) * (self.row.abs_diff(other.row) + 1)
        }
    }

    #[derive(Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
    struct Rect<'a> {
        area: usize,
        points: Vec<&'a Point>,
    }

    #[derive(Debug, Default)]
    pub struct Theater {
        points: Vec<Point>,
    }

    impl Theater {
        pub fn parse_input_file(&mut self, filename: &str) {
            self.points = io_utils::file_to_lines(filename)
                .map(|line| {
                    let mut coords = line.split(',')
                        .map(|coord| coord.parse::<usize>().unwrap());
                    Point {
                        col: coords.next().unwrap(),
                        row: coords.next().unwrap(),
                    }
                })
                .collect();
        }

        pub fn largest_area(&self) -> usize {
            let pairwise_areas: BinaryHeap<Rect> = BinaryHeap::from_iter(
                self.points.iter().combinations(2).map(|points| {
                    Rect {
                        area: points[0].rect_area(points[1]),
                        points,
                    }
                })
            );
            pairwise_areas.peek().unwrap().area
        }
    }
}

pub mod part_one {
    use crate::utils::solution::{Answer, Solution};
    use super::utils::Theater;

    #[derive(Debug, Default)]
    pub struct Soln {
        theater: Theater,
    }

    impl Solution for Soln {
        fn solve(&mut self, filename: &str) -> Answer {
            self.theater.parse_input_file(filename);
            Answer::Usize(self.theater.largest_area())
        }
    }

    #[cfg(test)]
    mod tests {
        use test_case::test_case;
        use crate::utils::{test_utils, solution::Answer};
        use super::*;
        use super::super::DAY;

        #[test_case(1, Answer::Usize(50); "example_1")]
        fn examples_are_correct(example_key: u8, answer: Answer) {
            test_utils::check_example_case(
                &mut Soln::default(),
                example_key,
                answer,
                &DAY,
            );
        }
    }    
}

pub mod part_two {
    use geo::{Contains, Coord, CoordsIter, LineString, Polygon, Rect};
    use itertools::Itertools;

    use crate::utils::{io_utils, solution::{Answer, Solution}};
    struct Rectangle {
        rect: Rect<f64>,
    }

    impl Rectangle {
        pub fn new(coords: Vec<Coord<f64>>) -> Self {
            Self {
                rect: Rect::new(coords[0], coords[1]),
            }
        }

        pub fn area(&self) -> usize {
            ((self.rect.width() + 1.0) * (self.rect.height() + 1.0)).round() as usize
        }

        pub fn contained_by(&self, polygon: &Polygon<f64>) -> bool {
            polygon.contains(&self.rect)
        }
    }

    #[derive(Debug, Default)]
    pub struct Soln {}

    impl Solution for Soln {
        fn solve(&mut self, filename: &str) -> Answer {
            let exterior: LineString<f64> = io_utils::file_to_lines(filename)
                .map(|line| {
                    let (x, y) = line.split_once(',').expect("Line is not comma-delimited coordinates.");
                    (x.parse::<f64>().unwrap(), y.parse::<f64>().unwrap())
                })
                .collect();
            let polygon = Polygon::new(exterior,vec![]);
            let mut largest_area: usize = 0;
                polygon.exterior()
                    .coords_iter()
                    .combinations(2)
                    .map(|coords| Rectangle::new(coords))
                    .for_each(|rectangle| {
                        if rectangle.area() > largest_area && rectangle.contained_by(&polygon) {
                            largest_area = rectangle.area()
                        }
                    });            
            Answer::Usize(largest_area)
        }
    }

    #[cfg(test)]
    mod tests {
        use test_case::test_case;
        use crate::utils::{test_utils, solution::Answer};
        use super::*;
        use super::super::DAY;

        #[test_case(1, Answer::Usize(24); "example_1")]
        fn examples_are_correct(example_key: u8, answer: Answer) {
            test_utils::check_example_case(
                &mut Soln::default(),
                example_key,
                answer,
                &DAY,
            );
        }
    }    
}