#[cfg(test)]
use crate::utils::Day;
#[cfg(test)]
const DAY: Day = crate::utils::Day { year: 2026, day: 8 };

mod utils {
    use lazy_static::lazy_static;
    use regex::Regex;

    use crate::utils::io_utils;

    lazy_static! {
        pub static ref SEED_RE: Regex = Regex::new(r"^Seed: (?<seed>\w+)").unwrap();
        pub static ref PASSWORD_START_RE: Regex = Regex::new(r"^Password start: (?<password_start>\d+)").unwrap();
        pub static ref PASSWORD_LENGTH_RE: Regex = Regex::new(r"^Password length: (?<password_length>\d+)").unwrap();
    }

    #[derive(Debug, Default)]
    pub struct PasswordGenerator {
        seed: Vec<char>,
        password_start: usize,
        password_length: usize,
    }

    impl PasswordGenerator {
        pub fn with_password_start_adder(password_start_adder: usize) -> Self {
            Self {
                seed: Vec::new(),
                password_start: password_start_adder,
                password_length: 0,
            }
        }

        pub fn parse_input_file(&mut self, filename: &str) {
            io_utils::file_to_lines(filename).for_each(|line| {
                if let Some(caps) = SEED_RE.captures(&line) {
                    self.seed = caps.name("seed").unwrap().as_str().chars().collect();
                } else if let Some(caps) = PASSWORD_START_RE.captures(&line) {
                    self.password_start += caps.name("password_start").unwrap().as_str().parse::<usize>().unwrap();
                } else if let Some(caps) = PASSWORD_LENGTH_RE.captures(&line) {
                    self.password_length = caps.name("password_length").unwrap().as_str().parse().unwrap();
                }
            });
        }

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

        pub fn password(&self) -> String {
            let start = self.password_start - 1;
            (start..start + self.password_length)
                .map(|p| self.seed[self.resolve(p)])
                .collect()
        }
    }
}

pub mod part_one {
    use crate::utils::solution::{Answer, Solution};
    use super::utils::PasswordGenerator;

    #[derive(Debug, Default)]
    pub struct Soln {
        password_generator: PasswordGenerator,
    }

    impl Solution for Soln {
        fn solve(&mut self, filename: &str) -> Answer {
            self.password_generator.parse_input_file(filename);
            Answer::String(self.password_generator.password())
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
    use crate::utils::solution::{Answer, Solution};
    use super::utils::PasswordGenerator;

    #[derive(Debug, Default)]
    pub struct Soln {
        password_generator: PasswordGenerator,
    }

    impl Solution for Soln {
        fn solve(&mut self, filename: &str) -> Answer {
            self.password_generator = PasswordGenerator::with_password_start_adder(100_000_000_000_000);
            self.password_generator.parse_input_file(filename);
            Answer::String(self.password_generator.password())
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