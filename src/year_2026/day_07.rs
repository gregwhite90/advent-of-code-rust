#[cfg(test)]
use crate::utils::Day;
#[cfg(test)]
const DAY: Day = crate::utils::Day { year: 2026, day: 7 };

mod utils {
    use std::collections::HashMap;
    use lazy_static::lazy_static;
    use regex::Regex;

    use crate::utils::io_utils;

    lazy_static! {
        pub static ref LITERAL_RE: Regex = Regex::new(r"^(?<id>\w+) is at (?<x>[\-\+]?[\-\d]+),(?<y>[\-\+]?[\d]+)").unwrap();
        pub static ref RELATIVE_RE: Regex = Regex::new(r"^(?<id>\w+) is (?<delta_x>[\-\+]?[\d]+),(?<delta_y>[\-\+]?[\d]+) from (?<reference>\w+)").unwrap();
        pub static ref BETWEEN_RE: Regex = Regex::new(r"^(?<id>\w+) is between (?<ref_a>\w+) and (?<ref_b>\w+)").unwrap();
    }

    #[derive(Debug)]
    enum LocationType {
        Literal,
        Relative(String, (i64, i64)),
        Between(String, String),
    }

    #[derive(Debug)]
    struct Location {
        id: String,
        location_type: LocationType,
        coords: Option<(i64, i64)>,
    }

    impl Location {
        fn from(input: &str) -> Self {
            if let Some(caps) = LITERAL_RE.captures(input) {
                let id = caps.name("id").unwrap().as_str().to_string();
                let x = caps.name("x").unwrap().as_str().parse().unwrap();
                let y = caps.name("y").unwrap().as_str().parse().unwrap();
                let location_type = LocationType::Literal;
                let coords = Some((x, y));
                Self {
                    id,
                    location_type,
                    coords,
                }
            } else if let Some (caps) = RELATIVE_RE.captures(input) {
                let id = caps.name("id").unwrap().as_str().to_string();
                let reference = caps.name("reference").unwrap().as_str().to_string();
                let delta_x = caps.name("delta_x").unwrap().as_str().parse().unwrap();
                let delta_y = caps.name("delta_y").unwrap().as_str().parse().unwrap();
                let location_type = LocationType::Relative(reference, (delta_x, delta_y));
                Self {
                    id,
                    location_type,
                    coords: None,
                }
            } else {
                let caps = BETWEEN_RE.captures(input).unwrap();
                let id = caps.name("id").unwrap().as_str().to_string();
                let ref_a = caps.name("ref_a").unwrap().as_str().to_string();
                let ref_b = caps.name("ref_b").unwrap().as_str().to_string();
                let location_type = LocationType::Between(ref_a, ref_b);
                Self {
                    id,
                    location_type,
                    coords: None,
                }
            }
        }
        
        fn resolve(&mut self, coords: (i64, i64)) {
            assert!(self.coords == None || self.coords == Some(coords));
            self.coords = Some(coords);
        }
    }

    #[derive(Debug, Default)]
    pub struct Locations {
        locations: HashMap<String, Location>,
    }

    impl Locations {
        pub fn parse_input_file(&mut self, filename: &str) {
            io_utils::file_to_lines(filename).for_each(|line| {
                let location = Location::from(&line);
                self.locations.insert(location.id.clone(), location);
            })
        }

        pub fn coordinates(&mut self, location_id: &str) -> (i64, i64) {
            let locn = self.locations.get(location_id).expect("Unknown location ID.");
            if let Some(coords) = locn.coords {
                return coords;
            }
            let coords = match &locn.location_type {
                LocationType::Literal => unreachable!("Literal location type must have Some coords."),
                LocationType::Relative(reference, (delta_x, delta_y)) => {
                    let (reference, delta_x, delta_y) = (reference.clone(), *delta_x, *delta_y);
                    let (ref_x, ref_y) = self.coordinates(&reference);
                    (ref_x + delta_x, ref_y + delta_y)
                },
                LocationType::Between(ref_a, ref_b) => {
                    let (ref_a, ref_b) = (ref_a.clone(), ref_b.clone());
                    let (ref_a_x, ref_a_y) = self.coordinates(&ref_a);
                    let (ref_b_x, ref_b_y) = self.coordinates(&ref_b);
                    ((ref_a_x + ref_b_x) / 2, (ref_a_y + ref_b_y) / 2)
                },
            };
            self.locations.get_mut(location_id).unwrap().resolve(coords);
            coords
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