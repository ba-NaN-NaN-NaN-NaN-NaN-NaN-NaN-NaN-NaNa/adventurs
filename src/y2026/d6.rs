use std::char::{self, ToLowercase};
use std::string::ParseError;
use std::thread::panicking;
use std::{collections::HashSet, hash::Hash};
use std::collections::{HashMap, VecDeque};
use crate::{grids::basic2d::{self, Grid2d, GridDirs8}, input};
use std::{fmt, i64};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Button {
    JustA(i64),
    MultA(i64),
    DivA(i64),
    ReplAB(i64,i64),
    Oct,
    Bksp,
}
use regex::Regex;

use lazy_static::lazy_static;
lazy_static! {
    static ref RE_JUST_A: Regex = Regex::new(r"^(\d)$").unwrap();
    static ref RE_MULT_A: Regex = Regex::new(r"^\*(\d)$").unwrap();
    static ref RE_DIV_A: Regex = Regex::new(r"^/(\d)$").unwrap();
    static ref RE_REPLACE: Regex = Regex::new(r"^(\d)->(\d)$").unwrap();
    static ref RE_OCT: Regex = Regex::new(r"^oct$").unwrap();
    static ref RE_BKSP: Regex = Regex::new(r"^bksp$").unwrap();
}

impl fmt::Display for Button {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let applied = match self {
            Button::JustA(a) => {
                write!(f,"[{}]", a);
            },
            Button::MultA(a) => {
                write!(f,"[*{}]", a);
            },
            Button::DivA(a) => {
                write!(f,"[/{}]", a);
            },
            Button::ReplAB(a,b) => {
                write!(f,"[{}->{}]", a,b);
            },
            Button::Oct => {
                write!(f,"[oct]");
            },
            Button::Bksp => {
                write!(f,"[bksp]");
            },
        };
        Ok(())
    }
}
impl Button {
    pub fn from_str(s: &str) -> Button {
        let content = s.strip_prefix("[").unwrap().strip_suffix("]").unwrap();
        if let Some(found) = RE_JUST_A.captures(content) { 
            let digit = &found[1];
            let a = i64::from_str_radix(digit, 10).unwrap();
            return Button::JustA(a)
        }
        if let Some(found) = RE_MULT_A.captures(content) { 
            let digit = &found[1];
            let a = i64::from_str_radix(digit, 10).unwrap();
            return Button::MultA(a)
        }
        if let Some(found) = RE_DIV_A.captures(content) { 
            let digit = &found[1];
            let a = i64::from_str_radix(digit, 10).unwrap();
            return Button::DivA(a)
        }
        if let Some(found) = RE_REPLACE.captures(content) { 
            let digit_a = &found[1];
            let digit_b = &found[2];
            let a = i64::from_str_radix(digit_a, 10).unwrap();
            let b = i64::from_str_radix(digit_b, 10).unwrap();
            return Button::ReplAB(a,b)
        }
        if let Some(_) = RE_OCT.captures(content) { 
            return Button::Oct
        }
        if let Some(_) = RE_BKSP.captures(content) { 
            return Button::Bksp
        }                        

        panic!("Can not parse '{}' as button.", content);
    }

    pub fn apply_to(&self, display:i64) -> Option<i64> {
        let applied = match self {
            Button::JustA(a) => {display*10 + a},
            Button::MultA(a) => {display*a},
            Button::DivA(a) => {display/a},
            Button::ReplAB(a,b) => {
                let as_str = display.to_string();
                let replaced = as_str.replace(&a.to_string(), &b.to_string());
                let back_to_i64 = i64::from_str_radix(&replaced, 10).unwrap();
                back_to_i64
            },
            Button::Oct => {
                // let as_str = display.to_string();
                let as_str = format!("{:o}", display);
                let back_to_i64 = match i64::from_str_radix(&as_str, 10) {
                    Ok(i) => { i },
                    Err(e) => {
                        // println!("Can not oct on display value '{}', got error {}", as_str, e);
                        return None
                    }
                };
                back_to_i64
            },
            Button::Bksp => {
                let res = display - (display % 10);
                res / 10
            },
        };
        let toreturn = if applied > 9999 {
            display
        } else {
            applied
        };

        println!("applied {:?} to {}, got {}", self, display, toreturn);
        Some(toreturn)
    }

    /*
    fn to_char(&self) -> char {
        match self {
            Color::Red => {'r'},
            Color::Orange => {'o'},
            Color::Yellow => {'y'},
            Color::Green => {'g'},
            Color::Blue => {'b'},
            Color::Violet => {'v'},
            Color::Any => {'?'},
        }
    }
     */
}


/*
#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct Day6 {
    patterns: Vec<BarCode>,
}
 */

#[derive(Clone, PartialEq, Eq, Debug)]
#[allow(dead_code)]
pub struct LedGrid {
    pairings: Vec<(i64,i64)>,
    neighs: HashMap<i64, HashSet<i64>>,
    corners: Vec<i64>,
    distances_0: HashMap<i64, i64>,
    distances_1: HashMap<i64, i64>,
    distances_2: HashMap<i64, i64>,
    distances_3: HashMap<i64, i64>,

    coords: HashMap<i64, (usize, usize)>,
    mesh: Vec<Vec<i64>>,
}

impl LedGrid {
    pub fn from_content(content: &str) -> LedGrid {
        let mut pairings: Vec<(i64,i64)> = Vec::new();
        let line = content.trim();
        let lines: Vec<&str> = line.split("\n").map(|s| s).collect();
        println!("Got frags {:#?}", lines);
        for line in lines {
            let trimmed = line.trim();
            if trimmed.len() == 0 { continue; }

            if let Some((src_str,tail_str)) = trimmed.split_once("-") {
                let tail_frags: Vec<&str> = tail_str.split(",").map(|f|f).collect();
                let src_i64 = i64::from_str_radix(src_str, 10).unwrap();
                for frag in tail_frags {
                    let dst_i64 = i64::from_str_radix(frag, 10).unwrap();
                    pairings.push((src_i64, dst_i64));
                }
            } else {
                panic!("dsjlh")
            }
        }
        pairings.sort();
        let neighs: HashMap<i64, HashSet<i64>> = HashMap::new();
        let corners: Vec<i64> = Vec::new();
        let distances: HashMap<i64,i64> = HashMap::new();
        
        let coords: HashMap<i64, (usize,usize)> = HashMap::new();
        let mesh: Vec<Vec<i64>> = Vec::new();
        LedGrid {
            pairings,
            neighs,
            corners,
            distances_0: distances.clone(),
            distances_1: distances.clone(),
            distances_2: distances.clone(),
            distances_3: distances.clone(),
            coords,
            mesh,
        }
    }

    pub fn populate_neighs(&mut self) {
        if self.neighs.len() > 0 {
            return
        }

        for (a,b) in self.pairings.iter() {
            if !self.neighs.contains_key(a) {
                self.neighs.insert(*a, HashSet::new());
            }
            if !self.neighs.contains_key(b) {
                self.neighs.insert(*b, HashSet::new());
            }
        }

        for (a,b) in self.pairings.iter() {
            self.neighs.get_mut(a).unwrap().insert(*b);
            self.neighs.get_mut(b).unwrap().insert(*a);
        }
    }

    pub fn corners(&mut self) -> Vec<i64> {
        if self.corners.len() > 0 {
            return self.corners.clone()
        }
        let mut toreturn: Vec<i64> = Vec::new();
        self.populate_neighs();
        for (src, dsts) in self.neighs.iter() {
            if dsts.len() == 2 {
                toreturn.push(*src);
            }
        }
        toreturn.sort();

        
        self.corners = toreturn.clone();
        toreturn
    }

    pub fn calc_distances(&mut self) {
        let corner = self.corners()[0];
        let distances_first = self.calc_distances_from(corner);
        self.distances_0 = distances_first;

        let corner = self.corners()[1];
        let distances_first = self.calc_distances_from(corner);
        self.distances_1 = distances_first;

        let corner = self.corners()[2];
        let distances_first = self.calc_distances_from(corner);
        self.distances_2 = distances_first;

        let corner = self.corners()[3];
        let distances_first = self.calc_distances_from(corner);
        self.distances_3 = distances_first;
    }

    pub fn calc_distances_from(&self, node_nr: i64) -> HashMap<i64,i64> {
        let mut toreturn: HashMap<i64, i64> = HashMap::new();
        toreturn.insert(node_nr, 0);

        let mut worklist: Vec<i64> = Vec::from([node_nr]);

        while worklist.len() > 0 {
            let subject = worklist.pop().unwrap();
            let subject_distance = *toreturn.get(&subject).unwrap();

            let neighs: &HashSet<i64> = self.neighs.get(&subject).unwrap();
            for neigh in neighs.iter() {
                if let Some(neigh_distance) = toreturn.get(neigh) {
                    if *neigh_distance > subject_distance + 1 {
                        // We have new closest distance, may propagate to neighs as well.
                        toreturn.insert(*neigh, subject_distance+1);
                        worklist.extend(self.neighs.get(&subject).unwrap());
                    }
                } else {
                    toreturn.insert(*neigh, subject_distance+1);
                    worklist.extend(self.neighs.get(&subject).unwrap());
                }
            }
        }
        toreturn
    }

    pub fn guess_coord(&self, node_nr:i64) -> (i64,i64) {
        // Guess along the diagonal at the known distance from corner 0 until it matches distance to corner 1.
        let side_len = match self.distances_0.len() {
            9 => 3,
            1681 => 41,
            _ => panic!("Side length panic, got '{}'", self.distances_0.len()),
        };

        let row = self.guess_row(node_nr);
        let dist_0:i64 = *self.distances_0.get(&node_nr).unwrap();

        let toreturn = (row,dist_0-row);
        // println!("For node {}, guessing {:?}", node_nr, toreturn);
        toreturn
    }

    pub fn guess_row(&self, node_nr: i64) -> i64 {
        // Assume corner 0 and 1 are along an edge.
        // Distance to a given node_nr = 
        //  - distance out from edge
        //  - partway in to the field to col of node_nr,
        //  - rest of distance back to edge
        //  - distance back in from edge
        let side_len = match self.distances_0.len() {
            9 => 3,
            1681 => 41,
            _ => panic!("Side length panic, got '{}'", self.distances_0.len()),
        };

        let dist_0:i64 = *self.distances_0.get(&node_nr).unwrap();
        let dist_1:i64 = *self.distances_2.get(&node_nr).unwrap();

        let total_dist = dist_0 + dist_1 + 1;
        let from_edge = (total_dist - side_len)/2;

        println!("For node_nr {} with distances {} and {}, we are {} from edge.", node_nr, dist_0, dist_1, from_edge);
        from_edge
    }

    pub fn populate_coords(&mut self) {
        if self.coords.len() > 0 { return };

        let side_len = match self.distances_0.len() {
            9 => 3,
            1681 => 41,
            _ => panic!("Side length panic, got '{}'", self.distances_0.len()),
        };

        let mut toreturn : Vec<Vec<i64>> = Vec::new();
        for _ in 0..side_len {
            let mut row: Vec<i64> = Vec::new();
            row.resize_with(side_len, || {0});
            toreturn.push(row);
        }

        for node in self.neighs.keys() {
            let (row, col) = self.guess_coord(*node);
            toreturn[row as usize][col as usize] = *node;
        }

        for row in toreturn.iter() {
            let line: String = row.iter().map(|s| format!("{:>5}", s)).collect();
            println!("{}", line);
        }

    }

    pub fn populate_mesh(&mut self) {
        if self.mesh.len() > 0 { return };
        self.populate_coords();

    }

    pub fn part1(&mut self) -> usize {
        
        let mut toreturn = 0;
        self.calc_distances();
        // println!("{:?}", self);

        for corner in self.corners.iter() {
            let dist_0 = self.distances_0.get(&corner).unwrap();
            let dist_1 = self.distances_1.get(&corner).unwrap();
            let dist_2 = self.distances_2.get(&corner).unwrap();
            let dist_3 = self.distances_3.get(&corner).unwrap();
            println!("Distance of corner {} is {}/{}/{}/{}", corner, dist_0, dist_1, dist_2, dist_3);
        }

        let mut toreturn = 0;
        for node in self.distances_0.keys() {
            let dist_0 = self.distances_0.get(&node).unwrap();
            let dist_1 = self.distances_1.get(&node).unwrap();
            let dist_2 = self.distances_2.get(&node).unwrap();
            let dist_3 = self.distances_3.get(&node).unwrap();
            if dist_0 == dist_1 && dist_1 == dist_2 && dist_2 == dist_3 {
                println!("Distance equal for all corners for node {} -> {}/{}/{}/{}", node, dist_0, dist_1, dist_2, dist_3);
                toreturn = *node;
            }
        }


        // println!("Part 1 ended with state {:?}", self);
        toreturn as usize
    }

    pub fn part2(&mut self) -> (usize,usize) {
        self.calc_distances();
        self.populate_mesh();
        let node_2026 = self.guess_coord(2026);
        (node_2026.0 as usize, node_2026.1 as usize)
    }
}




#[cfg(test)]
mod tests {
    // Run these tests using:
    // $ cargo test --package adventurs --bin adventurs -- y2025::d5::tests --nocapture

    

    use super::*;
    use crate::input;

    #[test]
    fn test_p1p2() {
        // Try non-seperate tests.
        // Run as: 
        // cargo test --package adventurs --bin adventurs -- y2025::d5::tests --nocapture
        {
            let pbuf = input::get_input("2026_d6_sample.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();

            let mut day6 = LedGrid::from_content(&content);
            println!("Got day6 {:?}", day6);
            let corners = day6.corners();
            println!("Got day6 corners {:?}", corners);
            assert_eq!(corners.len(), 4); // p1 sample
            assert_eq!(day6.part1(), 6); // p1 sample
        }
        {
            let pbuf = input::get_input("2026_d6.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();

            let mut day6 = LedGrid::from_content(&content);
            assert_eq!(day6.part1(), 1024); // p1 skarp
        }

        {
            let pbuf = input::get_input("2026_d6_sample.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();
            let mut day6 = LedGrid::from_content(&content);
            println!("Got day6 sample {:?}", day6);
            day6.part1();
            println!("Got day6 distances_0 {:?}", day6.distances_0);
            println!("Got day6 distances_1 {:?}", day6.distances_1);

            {
                let coords_8 = day6.guess_coord(8);
                /*
                assert_eq!(coords_8,(2,1));

                1 at 11,20 
                2 at 10,22 
                3 at 12,20,
                7  12,22.*/

            }

            // assert_eq!(day6.part2(), 888888888888); // p2 sample

        }
        
        {
            let pbuf = input::get_input("2026_d6.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();
            let mut day6 = LedGrid::from_content(&content);

            day6.calc_distances();
            day6.populate_mesh();

            println!("Coords nr 1: {:?}", day6.guess_coord(1));
            println!("Coords nr 2: {:?}", day6.guess_coord(2));
            println!("Coords nr 3: {:?}", day6.guess_coord(3));
            println!("Coords nr 2026: {:?}", day6.guess_coord(2026));

            // The light with ID 1 goes at coordinates 47,30.
            assert_eq!(day6.guess_coord(1), (47,30));
            
            // The light with ID 2 goes at coordinates 29,59.
            assert_eq!(day6.guess_coord(2), (29,59));

            // The light with ID 3 goes at coordinates 56,35.
            assert_eq!(day6.guess_coord(3), (56,35));

            day6.guess_coord(2026);

            assert_ne!(day6.part2(), (14, 14));
            assert_eq!(day6.part2(), (0,0)); // p2 skarp

        }
    }
}
