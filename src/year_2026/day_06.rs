#[cfg(test)]
use crate::utils::Day;
#[cfg(test)]
const DAY: Day = crate::utils::Day { year: 2026, day: 6 };

mod utils {
    use std::collections::{HashMap, HashSet};

    use crate::utils::io_utils;

    #[derive(Debug, Default)]
    pub struct Grid {
        grid: HashMap<i64, HashSet<i64>>,
    }

    impl Grid {
        pub fn from(filename: &str) -> Self {    
            let mut grid: HashMap<i64, HashSet<i64>> = HashMap::new();
            io_utils::file_to_lines(filename).for_each(|line| {
                let (l, r) = line.split_once('-').unwrap();
                let l: i64 = l.parse().unwrap();
                let rs: HashSet<i64> = r.split(',').map(|r_idx| {
                    r_idx.parse().unwrap()
                }).collect();
                grid.entry(l).or_default().extend(rs.iter());
                rs.iter().for_each(|r| {
                    grid.entry(*r).or_default().insert(l);
                });
            });
            Self { grid }
        }

        pub fn middle(&self) -> i64 {
            let mut g = self.grid.clone();
            while g.len() > 1 {
                let max_vs = g.values().map(|vs| vs.len()).max().unwrap();
                let to_remove: Vec<(i64, HashSet<i64>)> = g.iter()
                    .filter(|(_k, vs)| {
                        vs.len() < max_vs
                    })
                    .map(|(k, vs)| (*k, vs.clone()))
                    .collect();
                for (k, vs) in to_remove {
                    vs.iter().for_each(|v| {
                        g.entry(*v).and_modify(|vs| {
                            vs.remove(&k);
                        });
                    });
                    g.remove(&k);
                }
            }
            assert!(g.len() == 1);
            *g.keys().next().unwrap()
        }
    }
}

pub mod part_one {
    use crate::utils::solution::{Answer, Solution};
    use super::utils::Grid;

    #[derive(Debug, Default)]
    pub struct Soln {}

    impl Solution for Soln {
        fn solve(&mut self, filename: &str) -> Answer {
            let grid = Grid::from(filename);
            Answer::I64(grid.middle())
        }
    }

    #[cfg(test)]
    mod tests {
        use test_case::test_case;
        use crate::utils::{test_utils, solution::Answer};
        use super::*;
        use super::super::DAY;

        #[test_case(1, Answer::I64(6); "example_1")]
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