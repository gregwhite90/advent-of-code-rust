#[cfg(test)]
use crate::utils::Day;
#[cfg(test)]
const DAY: Day = crate::utils::Day { year: 2026, day: 5 };

mod utils {
    use lazy_static::lazy_static;
    use regex::Regex;

    lazy_static! {
        pub static ref APPEND_RE: Regex = Regex::new(r"^\[(?<a>\d+)\]").unwrap();
        pub static ref MULTIPLY_RE: Regex = Regex::new(r"^\[\*(?<a>\d+)\]").unwrap();
        pub static ref DIVIDE_RE: Regex = Regex::new(r"^\[\/(?<a>\d+)\]").unwrap();
        pub static ref REPLACE_RE: Regex = Regex::new(r"^\[(?<from>\d+)\->(?<to>\d+)\]").unwrap();
        pub static ref OCTAL_RE: Regex = Regex::new(r"^\[oct\]").unwrap();
        pub static ref BACKSPACE_RE: Regex = Regex::new(r"^\[bksp\]").unwrap();
    }


    pub enum Button {
        Append(u64),
        Multiply(u64),
        Divide(u64),
        Replace(u64, u64),
        Octal,
        Backspace,
    }

    impl Button {
        pub fn press(&self, cur: u64) -> u64 {
            match *self {
                Self::Append(a) => format!("{cur}{a}").parse().unwrap(),
                Self::Multiply(a) => cur * a,
                Self::Divide(a) => cur / a,
                Self::Replace(from, to) => cur.to_string().replace(&from.to_string(), &to.to_string()).parse().unwrap(),
                Self::Octal => format!("{cur:o}").parse().unwrap(),
                Self::Backspace => cur / 10,
            }
        }

        pub fn from(input: &str) -> Self {
            if let Some(caps) = APPEND_RE.captures(input) {
                Self::Append(caps.name("a").unwrap().as_str().parse().unwrap())
            } else if let Some(caps) = MULTIPLY_RE.captures(input) {
                Self::Multiply(caps.name("a").unwrap().as_str().parse().unwrap())
            } else if let Some(caps) = DIVIDE_RE.captures(input) {
                Self::Divide(caps.name("a").unwrap().as_str().parse().unwrap())
            } else if let Some(caps) = REPLACE_RE.captures(input) {
                Self::Replace(
                    caps.name("from").unwrap().as_str().parse().unwrap(),
                    caps.name("to").unwrap().as_str().parse().unwrap(),
                )
            } else if OCTAL_RE.is_match(input) {
                Self::Octal
            } else if BACKSPACE_RE.is_match(input) {
                Self::Backspace
            } else {
                unreachable!("Unrecognized input string for a button.");
            }
        }
    }

}

pub mod part_one {
    use std::{collections::HashSet, iter};

    use itertools::Itertools;

    use crate::utils::{io_utils, solution::{Answer, Solution}};
    use super::utils::Button;

    #[derive(Debug, Default)]
    pub struct Soln {}

    impl Solution for Soln {
        fn solve(&mut self, filename: &str) -> Answer {
            let buttons: Vec<Button> = io_utils::file_to_string(filename)
                .split(" ")
                .map(|btn| Button::from(btn))
                .collect();
            let mut cook_times: HashSet<u64> = HashSet::from([0]);
            // Inefficient, but likely needs to be revisited for part two anyway.
            (1..=3).for_each(|k| {
                iter::repeat_n(buttons.iter(), k)
                    .multi_cartesian_product()
                    .for_each(|btns| {
                        let mut val: u64 = 0;
                        btns.iter().for_each(|btn| val = btn.press(val));
                        cook_times.insert(val); 
                    });
            });
            Answer::U64(cook_times.iter().sum())
        }
    }

    #[cfg(test)]
    mod tests {
        use test_case::test_case;
        use crate::utils::{test_utils, solution::Answer};
        use super::*;
        use super::super::DAY;

        #[test_case(1, Answer::U64(4_268); "example_1")]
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
    use std::collections::{HashSet, VecDeque};

    use crate::utils::{io_utils, solution::{Answer, Solution}};
    use super::utils::Button;

    #[derive(Debug, Default)]
    pub struct Soln {}

    impl Solution for Soln {
        fn solve(&mut self, filename: &str) -> Answer {
            let max_digits: Option<usize> = Some(4);
            let buttons: Vec<Button> = io_utils::file_to_string(filename)
                .split(" ")
                .map(|btn| Button::from(btn))
                .collect();
            let mut cook_times: HashSet<u64> = HashSet::from([0]);
            let mut queue: VecDeque<u64> = VecDeque::from([0]);
            while let Some(cur) = queue.pop_front() {
                for btn in buttons.iter() {
                    let candidate = btn.press(cur);
                    if max_digits.is_some_and(|max_d| candidate.to_string().len() > max_d)
                        || !cook_times.insert(candidate)
                    {
                        continue;
                    }
                    queue.push_back(candidate);
                }
            }
            Answer::U64(cook_times.iter().sum())
        }
    }

    #[cfg(test)]
    mod tests {
        use test_case::test_case;
        use crate::utils::{test_utils, solution::Answer};
        use super::*;
        use super::super::DAY;

        #[test_case(1, Answer::U64(35_332_647); "example_1")]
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