#[cfg(test)]
use crate::utils::Day;
#[cfg(test)]
const DAY: Day = crate::utils::Day { year: 2026, day: 8 };

pub mod part_one {
    use lazy_static::lazy_static;
    use regex::Regex;

    use crate::utils::{io_utils, solution::{Answer, Solution}};

    lazy_static! {
        pub static ref SEED_RE: Regex = Regex::new(r"^Seed: (?<seed>\w+)").unwrap();
        pub static ref PASSWORD_START_RE: Regex = Regex::new(r"^Password start: (?<password_start>\d+)").unwrap();
        pub static ref PASSWORD_LENGTH_RE: Regex = Regex::new(r"^Password length: (?<password_length>\d+)").unwrap();
    }


    #[derive(Debug, Default)]
    pub struct Soln {
        seed: Vec<char>,
        password_start: usize,
        password_length: usize,
    }

    impl Solution for Soln {
        fn solve(&mut self, filename: &str) -> Answer {
            io_utils::file_to_lines(filename).for_each(|line| {
                if let Some(caps) = SEED_RE.captures(&line) {
                    self.seed = caps.name("seed").unwrap().as_str().chars().collect();
                } else if let Some(caps) = PASSWORD_START_RE.captures(&line) {
                    self.password_start = caps.name("password_start").unwrap().as_str().parse().unwrap();
                } else if let Some(caps) = PASSWORD_LENGTH_RE.captures(&line) {
                    self.password_length = caps.name("password_length").unwrap().as_str().parse().unwrap();
                }
            });

            let mut seq = self.seed.clone();
            let mut i = 0usize;
            while seq.len() < self.password_start + self.password_length - 1 {
                let start = seq.len();
                seq.extend_from_within(i..=2 * i);
                seq[start..].reverse();
                i += 1;
            }
            Answer::String(seq[self.password_start - 1..self.password_start - 1 + self.password_length].iter().collect())
        }
    }

    #[cfg(test)]
    mod tests {
        use test_case::test_case;
        use crate::utils::{test_utils, solution::Answer};
        use super::*;
        use super::super::DAY;

        #[test_case(1, Answer::String("dceacbed".to_string()); "example_1")]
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