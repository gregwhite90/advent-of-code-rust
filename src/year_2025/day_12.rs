#[cfg(test)]
use crate::utils::Day;
#[cfg(test)]
const _DAY: Day = crate::utils::Day { year: 2025, day: 12 };

pub mod part_one {
    use lazy_static::lazy_static;
    use regex::Regex;

    use crate::{utils::{io_utils, solution::{Answer, Solution}}};

    const PIECE_SIDE_SIZE: usize = 3;

    #[derive(Debug, Clone, Copy)]
    struct Piece {
        area: usize,
    }

    #[derive(Debug)]
    struct Case {
        rows: usize,
        cols: usize,
        counts: Vec<usize>,
    }

    impl Case {
        pub fn new(input: &str) -> Self {
            let captures = CASE_RE.captures(&input).expect("Case input must match expected format.");
            Self {
                rows: captures.name("rows").unwrap().as_str().parse().unwrap(),
                cols: captures.name("cols").unwrap().as_str().parse().unwrap(),
                counts: captures.name("counts").unwrap().as_str().split(' ')
                    .map(|count| count.parse().unwrap())
                    .collect(),
            }
        }
    }

    struct Puzzle {
        pieces: Vec<Piece>,
        cases: Vec<Case>,
    }

    impl Puzzle {
        pub fn impossible(&self, case_idx: usize) -> bool {
            self.cases[case_idx].counts.iter().zip(&self.pieces).map(|(count, piece)| {
                *count * piece.area
            }).sum::<usize>() > (self.cases[case_idx].rows * self.cases[case_idx].cols)            
        }

        pub fn definite(&self, case_idx: usize) -> bool {
            let piece_rows = self.cases[case_idx].rows / PIECE_SIDE_SIZE;
            let piece_cols = self.cases[case_idx].cols / PIECE_SIDE_SIZE;
            self.cases[case_idx].counts.iter().sum::<usize>() <= piece_rows * piece_cols
        }
        
        pub fn print_all(&self) {
            let mut count_impossible: usize = 0;
            let mut count_definite: usize = 0;
            (0..self.cases.len()).for_each(|case_idx| {
                match (self.impossible(case_idx), self.definite(case_idx)) {
                    (true, false)  => count_impossible += 1,
                    (false, true)  => count_definite += 1,
                    (false, false) => println!("UNKNOWN: {:#?}", self.cases[case_idx]),
                    (true, true)   => unreachable!("A case can not be both impossible and definite."),
                }
            });
            println!("IMPOSSIBLE: {}", count_impossible);
            println!("DEFINITE:   {}", count_definite);
        }
    }

    #[derive(Debug, Default, PartialEq, Eq)]
    enum Mode {
        #[default] Neither,
        Piece,
        Cases,
    }

    lazy_static! {
        pub static ref PIECE_START_LINE_RE: Regex = Regex::new(r"^(?<id>\d):").unwrap();
        pub static ref CASE_RE: Regex = Regex::new(r"(?<rows>\d+)x(?<cols>\d+): (?<counts>[\d ]+)").unwrap();
    }


    #[derive(Debug, Default)]
    pub struct Soln {}

    impl Solution for Soln {
        fn solve(&mut self, filename: &str) -> Answer {
            let mut pieces: Vec<Piece> = vec![];
            let mut cases: Vec<Case> = vec![];
            let mut mode: Mode = Mode::Neither;
            let mut cur_area: usize = 0;
            io_utils::file_to_lines(filename)
                .for_each(|line| {
                    if mode != Mode::Cases {
                        if line.is_empty() {
                            mode = Mode::Neither;
                        } else if PIECE_START_LINE_RE.is_match(&line) {
                            mode = Mode::Piece;
                        } else if mode == Mode::Neither && CASE_RE.is_match(&line) {
                            mode = Mode::Cases;
                        }
                    }
                    match mode {
                        Mode::Cases => {
                            cases.push(Case::new(&line));
                        },
                        Mode::Piece => {
                            cur_area += line.chars().filter(|ch| *ch == '#').count();
                        },
                        Mode::Neither => {
                            pieces.push(Piece { area: cur_area });
                            cur_area = 0;
                        },
                    }
                });
            let puzzle = Puzzle {
                pieces,
                cases,
            };
            puzzle.print_all();
            Answer::Usize(0)
        }
    }
}