#[cfg(test)]
use crate::utils::Day;
#[cfg(test)]
const DAY: Day = crate::utils::Day { year: 2026, day: 4 };

pub mod part_one {
    use std::collections::{HashMap, HashSet};

    use crate::utils::{io_utils, solution::{Answer, Solution}};
    #[derive(Debug, Default)]
    pub struct Soln {}

    impl Solution for Soln {
        fn solve(&mut self, filename: &str) -> Answer {
            Answer::Usize(
                io_utils::file_to_lines(filename)
                    .map(|line| {
                        let chars: Vec<(usize, char)> = line.char_indices()
                            .filter(|(_idx, ch)| *ch != '?')
                            .collect();
                        for i in 1..line.len() {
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
                        line.len()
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