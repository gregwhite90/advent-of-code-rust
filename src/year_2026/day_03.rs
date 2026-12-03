#[cfg(test)]
use crate::utils::Day;
#[cfg(test)]
const DAY: Day = crate::utils::Day { year: 2026, day: 3 };

pub mod part_one {
    use std::collections::{HashMap, HashSet};

    use itertools::Itertools;

    use crate::utils::{io_utils, solution::{Answer, Solution}};
    #[derive(Debug, Default)]
    pub struct Soln {}

    impl Solution for Soln {
        fn solve(&mut self, filename: &str) -> Answer {
            let mut trees: HashMap<usize, HashSet<usize>> = HashMap::new();
            let mut squares: usize = 0;
            io_utils::file_to_lines(filename).enumerate().for_each(|(row, line)| {
                trees.insert(
                    row,
                    line.char_indices()
                        .filter(|(_col, ch)| *ch == '#')
                        .map(|(col, _ch)| col)
                        .collect()
                );
            });
            trees.iter().for_each(|(row, cols)| {
                cols.iter().combinations(2).for_each(|col_combo| {
                    let side = col_combo[0].abs_diff(*col_combo[1]);
                    if let Some(bottom_cols) = trees.get(&(row + side)) {
                        if col_combo.iter().all(|c| bottom_cols.contains(c)) {
                            squares += 1;
                        }
                    }
                });
            });
            Answer::Usize(squares)
        }
    }

    #[cfg(test)]
    mod tests {
        use test_case::test_case;
        use crate::utils::{test_utils, solution::Answer};
        use super::*;
        use super::super::DAY;

        #[test_case(1, Answer::Usize(1); "example_1")]
        #[test_case(2, Answer::Usize(1); "example_2")]
        #[test_case(3, Answer::Usize(1); "example_3")]
        #[test_case(4, Answer::Usize(1); "example_4")]
        #[test_case(5, Answer::Usize(2); "example_5")]
        #[test_case(6, Answer::Usize(2); "example_6")]
        #[test_case(7, Answer::Usize(2); "example_7")]
        #[test_case(8, Answer::Usize(2); "example_8")]
        #[test_case(9, Answer::Usize(5); "example_9")]
        #[test_case(10, Answer::Usize(30); "example_10")]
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
    use std::collections::HashSet;

    use crate::utils::{io_utils, solution::{Answer, Solution}};
    #[derive(Debug, Default)]
    pub struct Soln {}

    impl Solution for Soln {
        fn solve(&mut self, filename: &str) -> Answer {
            let mut trees: HashSet<(usize, usize)> = HashSet::new();
            let mut squares: usize = 0;
            io_utils::file_to_lines(filename).enumerate().for_each(|(row, line)| {
                trees.extend(
                    line.char_indices()
                        .filter(|(_col, ch)| *ch == '#')
                        .map(|(col, _ch)| (row, col))
                );
            });
            trees.iter().for_each(|coords| {
                trees.iter()
                    .filter(|coords_b| coords_b.0 >= coords.0 && coords_b.1 > coords.1 && coords != *coords_b)
                    .for_each(|coords_b| {
                        let delta_row = coords_b.0 - coords.0;
                        let delta_col = coords_b.1 - coords.1;
                        if 
                            coords_b.1 >= delta_row
                            && trees.contains(&(coords_b.0 + delta_col, coords_b.1 - delta_row))
                            && coords_b.0 + delta_col >= delta_row
                            && coords_b.1 - delta_row >= delta_col
                            && trees.contains(&(coords_b.0 + delta_col - delta_row, coords_b.1 - delta_row - delta_col))
                        {
                            squares +=1;
                        }
                    });
            });
            Answer::Usize(squares)
        }
    }

    #[cfg(test)]
    mod tests {
        use test_case::test_case;
        use crate::utils::{test_utils, solution::Answer};
        use super::*;
        use super::super::DAY;

        #[test_case(11, Answer::Usize(1); "example_11")]
        #[test_case(12, Answer::Usize(1); "example_12")]
        #[test_case(13, Answer::Usize(1); "example_13")]
        #[test_case(14, Answer::Usize(1); "example_14")]
        #[test_case(15, Answer::Usize(6); "example_15")]
        #[test_case(16, Answer::Usize(6); "example_16")]
        #[test_case(17, Answer::Usize(5); "example_17")]
        #[test_case(18, Answer::Usize(196); "example_18")]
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