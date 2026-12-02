#[cfg(test)]
use crate::utils::Day;
#[cfg(test)]
const DAY: Day = crate::utils::Day { year: 2026, day: 2 };

pub mod part_one {
    use std::{cmp::Ordering, collections::HashMap};

    use crate::utils::{io_utils, solution::{Answer, Solution}};
    #[derive(Debug, Default)]
    pub struct Soln {}

    impl Solution for Soln {
        fn solve(&mut self, filename: &str) -> Answer {

            let waypoints = "roygbv";
            let indices = waypoints.char_indices()
                .map(|(idx, ch)| (ch, idx))
                .collect::<HashMap<char, usize>>();

            let mut steps: usize = 0;
            let mut cur: char = 'r';
            io_utils::file_to_string(filename).chars().for_each(|ch| {
                let idx_ch = indices.get(&ch).expect("Program contains unrecognized waypoint.");
                let idx_cur = indices.get(&cur).unwrap();
                steps += match idx_ch.cmp(&idx_cur) {
                    Ordering::Equal => waypoints.len(),
                    Ordering::Less => waypoints.len() - (idx_cur - idx_ch),
                    Ordering::Greater => idx_ch - idx_cur,
                };
                cur = ch;
            });

            Answer::Usize(steps)
        }
    }

    #[cfg(test)]
    mod tests {
        use test_case::test_case;
        use crate::utils::{test_utils, solution::Answer};
        use super::*;
        use super::super::DAY;

        #[test_case(1, Answer::Usize(16); "example_1")]
        #[test_case(2, Answer::Usize(11); "example_2")]
        #[test_case(3, Answer::Usize(30); "example_3")]
        #[test_case(4, Answer::Usize(35); "example_4")]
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
    use std::{cmp::Ordering, collections::HashMap};

    use itertools::Itertools;

use crate::utils::{io_utils, solution::{Answer, Solution}};
    #[derive(Debug, Default)]
    pub struct Soln {}

    impl Solution for Soln {
        fn solve(&mut self, filename: &str) -> Answer {

            // Depends on starting at 'r'. Could instead be done dynamically
            let waypoint_priorities = "rvbgyo";
            let priority_indices = waypoint_priorities.char_indices()
                .map(|(idx, ch)| (ch, idx))
                .collect::<HashMap<char, usize>>();

            let rearranged_program = io_utils::file_to_string(filename).chars().sorted_by_key(|ch|{
                priority_indices.get(&ch).expect("Program contains unrecognized waypoint.")
            }).collect::<String>();

            let waypoints = "roygbv";
            let indices = waypoints.char_indices()
                .map(|(idx, ch)| (ch, idx))
                .collect::<HashMap<char, usize>>();

            let mut steps: usize = 0;
            let mut cur: char = 'r';
            rearranged_program.chars().for_each(|ch| {
                let idx_ch = indices.get(&ch).expect("Program contains unrecognized waypoint.");
                let idx_cur = indices.get(&cur).unwrap();
                steps += match idx_ch.cmp(&idx_cur) {
                    Ordering::Equal => waypoints.len(),
                    Ordering::Less => waypoints.len() - (idx_cur - idx_ch),
                    Ordering::Greater => idx_ch - idx_cur,
                };
                cur = ch;
            });

            Answer::Usize(steps)
        }
    }

    #[cfg(test)]
    mod tests {
        use test_case::test_case;
        use crate::utils::{test_utils, solution::Answer};
        use super::*;
        use super::super::DAY;

        #[test_case(5, Answer::Usize(32); "example_5")]
        #[test_case(6, Answer::Usize(33); "example_6")]
        #[test_case(7, Answer::Usize(55); "example_7")]
        #[test_case(8, Answer::Usize(103); "example_8")]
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