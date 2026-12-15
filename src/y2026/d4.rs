use std::char::{self, ToLowercase};
use std::{collections::HashSet, hash::Hash};
use std::collections::VecDeque;
use crate::{grids::basic2d::{self, Grid2d, GridDirs8}, input};
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Any,
}

impl Color {
    pub fn from_char(ch: char) -> Color {
        match ch {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            '?' => Color::Any,
            _ => { panic!("jkh ")}
        }
    }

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
}


#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct Day4 {
    patterns: Vec<BarCode>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
#[allow(dead_code)]
pub struct BarCode {
    colors: Vec<Color>,
}

impl fmt::Display for BarCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_str())
    }
    
}

impl BarCode {
    pub fn from_line(line: &str) -> BarCode {
        let mut colors: Vec<Color> = Vec::new();
        for ch in line.chars() {
            colors.push(Color::from_char(ch));
        }
        BarCode { colors }
    }
    fn to_str(&self) -> String {
        self.colors.iter().map(|f| f.to_char()).collect()
    }

    pub fn part1_len(&self) -> usize {
        for candidate_len in 1..self.colors.len()+1 {
            if self.part1_can_fit(candidate_len) {
                return candidate_len
            }
        }
        panic!("part1_len() got NO fit for {:?}", self.colors);
    }

    pub fn part1_can_fit(&self, candidate_len: usize) -> bool {
        let mut instructions: Vec<Color> = Vec::new();
        instructions.resize_with(candidate_len, || {Color::Any});

        for i in 0..self.colors.len() {
            let color_to_fit = self.colors[i];
            if color_to_fit == Color::Any {
                continue;
            }
            let pos_to_fit = i % candidate_len;
            if instructions[pos_to_fit] == color_to_fit || instructions[pos_to_fit] == Color::Any {
                instructions[pos_to_fit] = color_to_fit;
            } else {
                return false
            }
        }
        let instr: String = instructions.iter().map(|c|c.to_char()).collect();
        println!("Success to fit {} into instructions {:#?} of len {}", self.to_str(), instr, candidate_len);
        true
    }
    
}

impl Day4 {
    pub fn from_lines(content: &str) -> Day4 {
        let mut patterns: Vec<BarCode> = Vec::new();

        for line in content.split("\n") {
            let trimmed = line.trim();
            if trimmed.len() == 0 {
                continue;
            }

            patterns.push(BarCode::from_line(trimmed));


            
        }


        Day4 {
            patterns,
        }
    }

    pub fn part1(&self) -> usize {
        let mut count: usize = 0;
        for patt in self.patterns.iter() {
            count += patt.part1_len();
        }

        count
    }

    
    #[allow(dead_code)]
    pub fn show(&self) {
        for pattern in self.patterns.iter() {
            println!(" > {}", pattern);
        }
    }


}




#[cfg(test)]
mod tests {
    // Run these tests using:
    // $ cargo test --package adventurs --bin adventurs -- y2025::d4::tests --nocapture

    

    use super::*;
    use crate::input;

    #[test]
    fn test_single_lines() {
        let code = BarCode::from_line("r");
        assert_eq!(1, code.part1_len());

        let code = BarCode::from_line("rrrrrrr");
        assert_eq!(1, code.part1_len());

        let code = BarCode::from_line("rrrbrrr");
        assert_eq!(4, code.part1_len());

        let code = BarCode::from_line("rrrbrrrbrrrb");
        assert_eq!(4, code.part1_len());

    }

    #[test]
    fn test_p1p2() {
        // Try non-seperate tests.
        // Run as: 
        // cargo test --package adventurs --bin adventurs -- y2025::d4::tests --nocapture
        {
            let pbuf = input::get_input("2026_d4_sample.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();

            let day4 = Day4::from_lines(&content);
            println!("Got day4 {:#?}", day4);
            assert_eq!(day4.part1(), 16); // p1 sample
        }
        {
            let pbuf = input::get_input("2026_d4.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();

            let day4 = Day4::from_lines(&content);
            assert_eq!(day4.part1(), 7968); // p1 skarp
        }

        {
            let pbuf = input::get_input("2026_d4_sample2.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();
            let single_line_content: String = content.replace("\n", "");
            let day4 = Day4::from_lines(&single_line_content);
            println!("Got day4 {:#?}", day4);
            assert_eq!(day4.part1(), 16); // p1 sample
        }
        {
            let pbuf = input::get_input("2026_d4.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();
            let single_line_content: String = content.replace("\n", "");
            let day4 = Day4::from_lines(&single_line_content);
            assert_eq!(day4.part1(), 1978); // p1 skarp
        }
    }
}
