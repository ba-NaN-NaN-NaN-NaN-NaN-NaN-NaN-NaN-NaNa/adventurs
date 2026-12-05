use std::char::{self, ToLowercase};
use std::string::ParseError;
use std::{collections::HashSet, hash::Hash};
use std::collections::VecDeque;
use crate::{grids::basic2d::{self, Grid2d, GridDirs8}, input};
use std::fmt;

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
pub struct Day5 {
    patterns: Vec<BarCode>,
}
 */

#[derive(Clone, PartialEq, Eq, Debug)]
#[allow(dead_code)]
pub struct Microwave {
    display: i64,
    buttons: HashSet<Button>,
    vals_encountered: HashSet<i64>,
}

impl Microwave {
    pub fn from_line(content: &str) -> Microwave {
        let mut buttons: HashSet<Button> = HashSet::new();
        let line = content.trim();
        let frags: Vec<&str> = line.split(" ").map(|s| s).collect();
        println!("Got frags {:#?}", frags);
        for frag in frags {
            buttons.insert(Button::from_str(frag));
        }
        let mut vals_encountered: HashSet<i64> = HashSet::new();
        vals_encountered.insert(0);
        Microwave {
            display: 0, 
            buttons,
            vals_encountered,
        }
    }

    pub fn press_every_button(&mut self, origins: &HashSet<i64>) -> HashSet<i64> {
        let mut new_results: HashSet<i64> = HashSet::new();
        for origin in origins.iter() {
            for button in self.buttons.iter() {
                let next_val = button.apply_to(*origin);
                match next_val {
                    Some(n) => new_results.insert(n),
                    None => {
                        println!("Ignoring button {:?} for display {}", button, origin);
                        true
                    },
                };
            };
        };
        new_results
    }

    pub fn part1(&mut self) -> usize {
        let origins = self.vals_encountered.clone();
        let mut results = self.vals_encountered.clone();

        // First press
        let added_by_one = self.press_every_button(&results);
        results.extend(added_by_one);

        // Second press
        let added_by_second = self.press_every_button(&results);
        results.extend(added_by_second);

        // Third press
        let added_by_third = self.press_every_button(&results);
        results.extend(added_by_third);

        self.vals_encountered = results;

        let mut ordered_vals: Vec<i64> = self.vals_encountered.iter().map(|n|*n).collect();
        ordered_vals.sort();
        println!("Encountered vals {:?}", ordered_vals);
        let mut toreturn = 0;
        for val in ordered_vals.iter() {
            toreturn += val;
        }
        toreturn as usize
    }

    pub fn part2(&mut self) -> usize {
        let mut worklist: Vec<i64> = Vec::new();
        let mut has_visited_worklist: HashSet<i64> = HashSet::new();
        worklist.push(0);

        while worklist.len() > 0 {
            let to_process = worklist.pop().unwrap();
            for button in self.buttons.iter() {
                let new_dst = button.apply_to(to_process).unwrap();
                self.vals_encountered.insert(new_dst);
                if !has_visited_worklist.contains(&new_dst) {
                    worklist.push(new_dst);
                    has_visited_worklist.insert(new_dst);
                }
            }
        }

        let mut ordered_vals: Vec<i64> = self.vals_encountered.iter().map(|n|*n).collect();
        ordered_vals.sort();
        println!("Encountered vals {:?}", ordered_vals);
        let mut toreturn = 0;
        for val in ordered_vals.iter() {
            toreturn += val;
        }
        toreturn as usize
    }
    

}




#[cfg(test)]
mod tests {
    // Run these tests using:
    // $ cargo test --package adventurs --bin adventurs -- y2025::d5::tests --nocapture

    

    use super::*;
    use crate::input;

    #[test]
    fn test_single_lines() {
        let button_div_2 = Button::from_str("[/2]");
        assert_eq!("[/2]", button_div_2.to_string());
        assert_eq!(40, button_div_2.apply_to(81).unwrap());

        let button_oct = Button::from_str("[oct]");
        assert_eq!("[oct]", button_oct.to_string());
        assert_eq!(173, button_oct.apply_to(123).unwrap());
        assert_eq!(255, button_oct.apply_to(173).unwrap());
    }

    #[test]
    fn test_p1p2() {
        // Try non-seperate tests.
        // Run as: 
        // cargo test --package adventurs --bin adventurs -- y2025::d5::tests --nocapture
        {
            let pbuf = input::get_input("2026_d5_sample.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();

            let mut day5 = Microwave::from_line(&content);
            println!("Got day5 {:#?}", day5);
            assert_eq!(day5.part1(), 4268); // p1 sample
        }
        {
            let pbuf = input::get_input("2026_d5.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();

            let mut day5 = Microwave::from_line(&content);
            assert_eq!(day5.part1(), 23141); // p1 skarp
        }

        {
            let pbuf = input::get_input("2026_d5_sample.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();
            let single_line_content: String = content.replace("\n", "");
            let mut day5 = Microwave::from_line(&single_line_content);
            println!("Got day5 {:#?}", day5);
            assert_eq!(day5.part2(), 35332647); // p2 sample
        }
        {
            let pbuf = input::get_input("2026_d5.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();
            let single_line_content: String = content.replace("\n", "");
            let mut day5 = Microwave::from_line(&single_line_content);
            assert_eq!(day5.part2(), 40354128); // p2 skarp
        }
    }
}
