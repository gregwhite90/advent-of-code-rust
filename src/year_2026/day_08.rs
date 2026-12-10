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

pub mod part_two {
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
                    self.password_start = 100_000_000_000_000usize + caps.name("password_start").unwrap().as_str().parse::<usize>().unwrap();
                } else if let Some(caps) = PASSWORD_LENGTH_RE.captures(&line) {
                    self.password_length = caps.name("password_length").unwrap().as_str().parse().unwrap();
                }
            });

            let start = self.password_start - 1;
            Answer::String(
                (start..start + self.password_length)
                    .map(|p| self.seed[self.resolve(p)])
                    .collect()
            )
        }
    }

    impl Soln {
        /// Maps a 0-indexed position in the generated sequence back to the
        /// seed index it was ultimately copied from.
        ///
        /// Step `i` appends the reverse of `seq[i..=2i]` starting at
        /// `L + i(i+1)/2`. Offset `j` within that block came from `2i - j`.
        fn resolve(&self, mut p: usize) -> usize {
            let l = self.seed.len();
            while p >= l {
                let m = (p - l) as u64;
                let i = ((8 * m + 1).isqrt() - 1) / 2;
                let j = m - i * (i + 1) / 2;
                p = (2 * i - j) as usize;
            }
            p
        }
    }

    #[cfg(test)]
    mod tests {
        use test_case::test_case;
        use crate::utils::{test_utils, solution::Answer};
        use super::*;
        use super::super::DAY;

        #[test_case(1, Answer::String("edebcaac".to_string()); "example_1")]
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