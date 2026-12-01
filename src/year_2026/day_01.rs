#[cfg(test)]
use crate::utils::Day;
#[cfg(test)]
const DAY: Day = crate::utils::Day { year: 2026, day: 1 };

pub mod part_one {
    use std::collections::HashMap;

    use crate::utils::{io_utils, solution::{Answer, Solution}};
    #[derive(Debug, Default)]
    pub struct Soln {}

    impl Solution for Soln {
        fn solve(&mut self, filename: &str) -> Answer {
            let mut counter: HashMap<usize, usize> = HashMap::new();

            io_utils::file_to_lines(filename)
                .for_each(|line| {
                    let id: usize = line.parse().expect("Not an unsigned int.");
                    counter.entry(id).and_modify(|count| *count += 1).or_insert(1);
                });

            let mut entries = counter.into_iter()
                .collect::<Vec<_>>();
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