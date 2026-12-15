use std::char::{self, ToLowercase};
use std::string::ParseError;
use std::thread::panicking;
use std::{collections::HashSet, hash::Hash};
use std::collections::{HashMap, VecDeque};
use crate::{grids::basic2d::{self, Grid2d, GridDirs8}, input};
use std::{fmt, i64};



#[derive(Clone, PartialEq, Eq, Debug)]
#[allow(dead_code)]
pub struct Password {
    seed: String,
    password_start: usize,
    password_length: usize,
    expanded: String,
}

impl Password {
    pub fn from_content(content: &str) -> Password {
        let mut pairings: Vec<(i64,i64)> = Vec::new();
        let line = content.trim();
        let lines: Vec<&str> = line.split("\n").map(|s| s).filter(|s| s.len() > 0).collect();
        println!("Got lines {:#?}", lines);

        let (_, seed) = lines[0].split_once(": ").unwrap();
        let (_, password_start) = lines[1].split_once(": ").unwrap();
        let (_, password_length) = lines[2].split_once(": ").unwrap();

        Password {
            seed:seed.to_string(),
            password_start: usize::from_str_radix(password_start, 10).unwrap(),
            password_length: usize::from_str_radix(password_length, 10).unwrap(),
            expanded: "".to_string(),
        }
    }

    pub fn grow_as_needed(&mut self) {
        let mut expanded:String = self.seed.clone();
        let mut step = 0;
        while expanded.len() < self.password_start + self.password_length + 20 {
            let frag: String = expanded[step..2*step+1].chars().rev().collect();
            println!("Adding frag {}", frag);
            expanded = expanded + &frag;
            step += 1;
        }
        println!("Expanded to {}", expanded);
        self.expanded = expanded;
    }


    pub fn get_password(&mut self) -> String {
        self.grow_as_needed();

        let idx = self.password_start-1;
        let toreturn = self.expanded[idx..idx+self.password_length].to_string();
        toreturn.to_string()
    }
    pub fn part1(&mut self) -> String {
        self.get_password()
    }


    pub fn part2(&mut self) -> String {
        "".to_string()
    }
}




#[cfg(test)]
mod tests {
    // Run these tests using:
    // $ cargo test --package adventurs --bin adventurs -- y2025::d5::tests --nocapture

    

    use super::*;
    use crate::input;

    #[test]
    fn test_xsa() {
        let mut d8 = Password {
            seed: "ab".to_string(),
            expanded: "".to_string(),
            password_length:2,
            password_start:1,
        };
        assert_eq!("ab", d8.get_password());

        d8.password_start = 2;
        assert_eq!("ba", d8.get_password());
    }



    #[test]
    fn test_p1p2() {
        // Try non-seperate tests.
        // Run as: 
        // cargo test --package adventurs --bin adventurs -- y2025::d5::tests --nocapture
        {
            let pbuf = input::get_input("2026_d8_sample.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();

            let mut day8 = Password::from_content(&content);
            println!("Got day8 {:?}", day8);
            assert_eq!(day8.part1(), "dceacbed"); // p1 sample
        }
        {
            let pbuf = input::get_input("2026_d8.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();

            let mut day8 = Password::from_content(&content);
            assert_eq!(day8.part1(), "gvhjrvqpmrhjqpmg"); // p1 skarp
        }

        {
            let pbuf = input::get_input("2026_d8_sample.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();
            let mut day8 = Password::from_content(&content);
            println!("Got day8 sample {:?}", day8);
            assert_eq!(day8.part2(), "edebcaac"); // p1 sample
        }
        
        {
            let pbuf = input::get_input("2026_d8.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();
            let mut day8 = Password::from_content(&content);           
            assert_eq!(day8.part2(), "-1"); // p2 skarp

        }
    }
}
