#[cfg(test)]
use crate::utils::Day;
#[cfg(test)]
const DAY: Day = crate::utils::Day { year: 2026, day: 7 };

mod utils {
    use std::collections::HashMap;
    use lazy_static::lazy_static;
    use regex::Regex;
    use z3::{SatResult, Solver, ast::{Bool, Real}};

    use crate::utils::io_utils;

    lazy_static! {
        pub static ref LITERAL_RE: Regex = Regex::new(r"^(?<id>\w+) is at (?<x>[\-\+]?[\-\d]+),(?<y>[\-\+]?[\d]+)").unwrap();
        pub static ref RELATIVE_RE: Regex = Regex::new(r"^(?<id>\w+) is (?<delta_x>[\-\+]?[\d]+),(?<delta_y>[\-\+]?[\d]+) from (?<reference>\w+)").unwrap();
        pub static ref BETWEEN_RE: Regex = Regex::new(r"^(?<id>\w+) is between (?<ref_a>\w+) and (?<ref_b>\w+)").unwrap();
    }

    #[derive(Debug)]
    enum Constraint {
        /// id = reference + delta
        Offset { id: String, reference: String, delta: (i64, i64) },
        /// 2 * mid = a + b
        Midpoint { mid: String, a: String, b: String },
    }

    #[derive(Debug, Default)]
    pub struct Locations {
        known: HashMap<String, (i64, i64)>,
        constraints: Vec<Constraint>,
    }

    impl Locations {
        pub fn parse_input_file(&mut self, filename: &str) {
            io_utils::file_to_lines(filename).for_each(|line| self.parse_line(&line))
        }

        fn parse_line(&mut self, input: &str) {
            if let Some(caps) = LITERAL_RE.captures(input) {
                let id = caps.name("id").unwrap().as_str().to_string();
                let x = caps.name("x").unwrap().as_str().parse().unwrap();
                let y = caps.name("y").unwrap().as_str().parse().unwrap();
                self.known.insert(id, (x, y));
            } else if let Some(caps) = RELATIVE_RE.captures(input) {
                let id = caps.name("id").unwrap().as_str().to_string();
                let reference = caps.name("reference").unwrap().as_str().to_string();
                let delta_x = caps.name("delta_x").unwrap().as_str().parse().unwrap();
                let delta_y = caps.name("delta_y").unwrap().as_str().parse().unwrap();
                self.constraints.push(Constraint::Offset { id, reference, delta: (delta_x, delta_y) });
            } else {
                let caps = BETWEEN_RE.captures(input).expect("Unrecognized input line.");
                let mid = caps.name("id").unwrap().as_str().to_string();
                let a = caps.name("ref_a").unwrap().as_str().to_string();
                let b = caps.name("ref_b").unwrap().as_str().to_string();
                self.constraints.push(Constraint::Midpoint { mid, a, b });
            }
        }

        /// Repeatedly applies constraints, filling in any unknown location that can be
        /// derived from known ones, until a full pass learns nothing new.
        fn propagate(&mut self) {
            loop {
                let mut progress = false;
                for c in &self.constraints {
                    let get = |id: &String| self.known.get(id).copied();
                    let found = match c {
                        Constraint::Offset { id, reference, delta: (dx, dy) } => {
                            match (get(id), get(reference)) {
                                (None, Some((x, y))) => Some((id, (x + dx, y + dy))),
                                (Some((x, y)), None) => Some((reference, (x - dx, y - dy))),
                                _ => None,
                            }
                        },
                        Constraint::Midpoint { mid, a, b } => match (get(mid), get(a), get(b)) {
                            (None, Some(a), Some(b)) => Some((mid, ((a.0 + b.0) / 2, (a.1 + b.1) / 2))),
                            (Some(m), None, Some(b)) => Some((a, (2 * m.0 - b.0, 2 * m.1 - b.1))),
                            (Some(m), Some(a), None) => Some((b, (2 * m.0 - a.0, 2 * m.1 - a.1))),
                            _ => None,
                        },
                    };
                    if let Some((id, coords)) = found {
                        self.known.insert(id.clone(), coords);
                        progress = true;
                    }
                }
                if !progress {
                    break;
                }
            }
        }

        pub fn coordinates(&mut self, location_id: &str) -> (i64, i64) {
            self.propagate();
            *self.known.get(location_id).expect("Location could not be resolved.")
        }

        /// Solves every constraint simultaneously with z3, for locations that local
        /// propagation can't reach. Uses Real (not Int) variables: a few locations the
        /// input never relies on are forced to half-integer coordinates, which would make
        /// an all-integer model unsatisfiable. Panics unless the location is uniquely
        /// determined and lands on integer coordinates.
        pub fn coordinates_z3(&self, location_id: &str) -> (i64, i64) {
            let mut vars: HashMap<String, (Real, Real)> = HashMap::new();
            let mut var = |id: &str| -> (Real, Real) {
                vars.entry(id.to_string())
                    .or_insert_with(|| (
                        Real::new_const(format!("{id}_x")),
                        Real::new_const(format!("{id}_y")),
                    ))
                    .clone()
            };
            let int = |n: i64| Real::from_rational(n, 1);

            let solver = Solver::new();
            for (id, &(x, y)) in &self.known {
                let (vx, vy) = var(id);
                solver.assert(vx.eq(int(x)));
                solver.assert(vy.eq(int(y)));
            }
            for constraint in &self.constraints {
                match constraint {
                    Constraint::Offset { id, reference, delta: (dx, dy) } => {
                        let ((ix, iy), (rx, ry)) = (var(id), var(reference));
                        solver.assert(ix.eq(rx + int(*dx)));
                        solver.assert(iy.eq(ry + int(*dy)));
                    },
                    Constraint::Midpoint { mid, a, b } => {
                        let ((mx, my), (ax, ay), (bx, by)) = (var(mid), var(a), var(b));
                        solver.assert((mx * int(2)).eq(ax + bx));
                        solver.assert((my * int(2)).eq(ay + by));
                    },
                }
            }
            assert_eq!(solver.check(), SatResult::Sat, "Constraints are contradictory.");

            let (tx, ty) = var(location_id);
            let model = solver.get_model().unwrap();
            let x = model.eval(&tx, true).unwrap();
            let y = model.eval(&ty, true).unwrap();

            // Uniqueness: no other model may place the location anywhere else.
            solver.assert(Bool::or(&[tx.ne(&x), ty.ne(&y)]));
            assert_eq!(solver.check(), SatResult::Unsat, "Location is not uniquely determined.");

            let to_int = |v: &Real| {
                let (n, d) = v.as_rational().expect("Coordinate does not fit in i64.");
                assert_eq!(d, 1, "Location is not at integer coordinates.");
                n
            };
            (to_int(&x), to_int(&y))
        }
    }
}

pub mod part_one {
    use crate::utils::solution::{Answer, Solution};
    use super::utils::Locations;

    #[derive(Debug, Default)]
    pub struct Soln {
        locations: Locations,
    }

    impl Solution for Soln {
        fn solve(&mut self, filename: &str) -> Answer {
            self.locations.parse_input_file(filename);
            let (x, y) = self.locations.coordinates("SHOVEL");
            Answer::String(format!("{},{}", x, y))
        }
    }

    #[cfg(test)]
    mod tests {
        use test_case::test_case;
        use crate::utils::{test_utils, solution::Answer};
        use super::*;
        use super::super::DAY;

        #[test_case(1, Answer::String("10185,13797".to_string()); "example_1")]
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
    use super::utils::Locations;

    #[derive(Debug, Default)]
    pub struct Soln {
        locations: Locations,
    }

    impl Solution for Soln {
        fn solve(&mut self, filename: &str) -> Answer {
            self.locations.parse_input_file(filename);
            let (x, y) = self.locations.coordinates_z3("X");
            Answer::String(format!("{},{}", x, y))
        }
    }
}