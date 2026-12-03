#[cfg(test)]
use crate::utils::Day;
#[cfg(test)]
const DAY: Day = crate::utils::Day { year: 2026, day: 1 };

mod utils {
    pub fn parse_file(filename: &str) -> Vec<(usize, usize)> {
        use std::collections::HashMap;
        use crate::utils::io_utils;

        let mut counter: HashMap<usize, usize> = HashMap::new();

        io_utils::file_to_lines(filename)
            .for_each(|line| {
                let id: usize = line.parse().expect("Not an unsigned int.");
                counter.entry(id).and_modify(|count| *count += 1).or_insert(1);
            });

        counter.into_iter().collect::<Vec<(usize, usize)>>()

    }
}

pub mod part_one {
    use crate::utils::solution::{Answer, Solution};
    use super::utils;
    #[derive(Debug, Default)]
    pub struct Soln {}

    impl Solution for Soln {
        fn solve(&mut self, filename: &str) -> Answer {
            let mut entries = utils::parse_file(filename);
            entries.sort_unstable_by(|a, b| b.1.cmp(&a.1));
            entries.truncate(3);
            Answer::Usize(entries.into_iter().map(|(id, _count)| id).product())
        }
    }

    #[cfg(test)]
    mod tests {
        use test_case::test_case;
        use crate::utils::{test_utils, solution::Answer};
        use super::*;
        use super::super::DAY;

        #[test_case(1, Answer::Usize(186_276); "example_1")]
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
    use super::utils;
    #[derive(Debug, Default)]
    pub struct Soln {}

    impl Solution for Soln {
        fn solve(&mut self, filename: &str) -> Answer {
            let mut entries = utils::parse_file(filename);
            entries.sort_unstable_by(|a, b| a.1.cmp(&b.1));
            entries.truncate(3);
            Answer::Usize(entries.into_iter().map(|(id, _count)| id).product())
        }
    }

    #[cfg(test)]
    mod tests {
        use test_case::test_case;
        use crate::utils::{test_utils, solution::Answer};
        use super::*;
        use super::super::DAY;

        #[test_case(1, Answer::Usize(193_050); "example_1")]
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
