#[cfg(test)]
use crate::utils::Day;
#[cfg(test)]
const DAY: Day = crate::utils::Day { year: 2026, day: 4 };

mod utils {
    use std::collections::{HashMap, HashSet};

    pub fn min_instructions(input: &str) -> usize {
        let chars: Vec<(usize, char)> = input.char_indices()
            .filter(|(_idx, ch)| *ch != '?')
            .collect();
        for i in 1..input.len() {
            let mut char_mods: HashMap<usize, HashSet<char>> = HashMap::new();
            chars.iter().for_each(|(idx, ch)| {
                char_mods.entry(idx % i)
                    .or_default()
                    .insert(*ch);
            });
            if char_mods.iter().all(|(_idx_mod, chars)| chars.len() <= 1) {
                return i;
            }
        }
        input.len()
    }
}

pub mod part_one {
    use crate::utils::{io_utils, solution::{Answer, Solution}};
    use super::utils;

    #[derive(Debug, Default)]
    pub struct Soln {}

    impl Solution for Soln {
        fn solve(&mut self, filename: &str) -> Answer {
            Answer::Usize(
                io_utils::file_to_lines(filename)
                    .map(|line| {
                        utils::min_instructions(&line)
                    })
                    .sum()
            )
        }
    }

    #[cfg(test)]
    mod tests {
        use test_case::test_case;
        use crate::utils::{test_utils, solution::Answer};
        use super::*;
        use super::super::DAY;

        #[test_case(1, Answer::Usize(16); "example_1")]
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
    use crate::utils::{io_utils, solution::{Answer, Solution}};
    use super::utils;

    #[derive(Debug, Default)]
    pub struct Soln {}

    impl Solution for Soln {
        fn solve(&mut self, filename: &str) -> Answer {
            let input = io_utils::file_to_string(filename).replace(['\n', '\r'], "");
            Answer::Usize(utils::min_instructions(&input))
        }
    }

    #[cfg(test)]
    mod tests {
        use test_case::test_case;
        use crate::utils::{test_utils, solution::Answer};
        use super::*;
        use super::super::DAY;

        #[test_case(2, Answer::Usize(16); "example_2")]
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