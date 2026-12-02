use std::collections::{HashMap, VecDeque};
use regex::Regex;
use crate::input;

#[allow(dead_code)]
pub fn calc_deltas(input: &Vec<i64>) -> Vec<i64> {
    let mut toreturn = Vec::new();
    for n in 0..(input.len()-1) {
        toreturn.push(input.get(n+1).unwrap()-input.get(n).unwrap());
    }

    toreturn
}


#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct Dial {
    pos: i64,
    count_land_on: i64,
    count_pass: i64,
}



fn from_lines(cleaned: Vec<String>) -> Vec<i64> {
    let mut left: Vec<i64> = Vec::new();
    
    for line in cleaned.iter() {
        let int_line = line.replace("L", "-").replace("R", "+");
        let parts = input::line_to_intvec(int_line.as_str());
        left.push(parts[0]);
    }
    left
}


/*
fn apply_turn(starting_pos: i64, turn: i64) -> (i64, i64, i64) {
    let new_pos = starting_pos;
    let pass_count = 0;
    let land_on_count = 0;
    return 

}
*/


#[allow(dead_code)]
impl Dial {
    fn new() -> Dial {
        return Dial {
            pos: 50,
            count_land_on: 0,
            count_pass:0,
        }
    }


    fn apply_turns(&mut self, turns: Vec<i64>) {

    }
    fn apply_left_turn(&mut self, steps: i64) {
        if steps < 0 {panic!("fd")}
        self.pos -= steps;

        if self.pos % 100 == 0 {
            if self.pos == -100 {
                self.count_land_on += 1;
                self.pos = 0;
            } else {
                self.count_pass += steps/100;
                self.count_pass -= 1;
                self.count_land_on += 1;
                self.pos = 0;
            }
        } else {
            while self.pos < 0 {
                self.count_pass += 1;
                self.pos += 100;
            }
        }


    }
    fn apply_right_turn(&mut self, steps: i64) {
        if steps < 0 {panic!("fd")}
        self.pos += steps;

        if self.pos % 100 == 0 {
            if self.pos == 0 {
                panic!("fd")
            } else if self.pos == 100 {
                self.count_land_on += 1;
                self.pos = 0;
            } else {
                self.count_pass += steps/100;
                self.count_pass -= 1;
                self.count_land_on += 1;
                self.pos = 0;
            }
        } else {
            while self.pos > 100 {
                self.count_pass += 1;
                self.pos -= 100;
            }
        }

    }
}


pub fn three_largest(i:i64, j:i64,k:i64,l:i64, counts: &HashMap<i64,i64>) -> (i64,i64,i64) {
    if counts[&i] <= counts[&j] && counts[&i] <= counts[&k] && counts[&i] <= counts[&l] {
        (j,k,l)
    } else if counts[&j] <= counts[&i] && counts[&j] <= counts[&k] && counts[&j] <= counts[&l] {
        (i,k,l)
    } else if counts[&k] <= counts[&i] && counts[&k] <= counts[&j] && counts[&k] <= counts[&l] {
        (i,j,l)
    } else if counts[&l] <= counts[&i] && counts[&l] <= counts[&k] && counts[&l] <= counts[&j] {
        (i,k,j)
    } else {
        panic!("KJH");
    }
}

pub fn three_smallest(i:i64, j:i64,k:i64,l:i64, counts: &HashMap<i64,i64>) -> (i64,i64,i64) {
    if counts[&i] >= counts[&j] && counts[&i] >= counts[&k] && counts[&i] >= counts[&l] {
        (j,k,l)
    } else if counts[&j] >= counts[&i] && counts[&j] >= counts[&k] && counts[&j] >= counts[&l] {
        (i,k,l)
    } else if counts[&k] >= counts[&i] && counts[&k] >= counts[&j] && counts[&k] >= counts[&l] {
        (i,j,l)
    } else if counts[&l] >= counts[&i] && counts[&l] >= counts[&k] && counts[&l] >= counts[&j] {
        (i,k,j)
    } else {
        panic!("KJH");
    }
}

#[allow(dead_code)]
pub fn part1(input: &str) -> i64 {
    // let mut dial = Dial::new();
    // let mut lines: Vec<String> = Vec::new();
    let vals = input::rows_to_ints(input);
    println!("Got {} ints", &vals.len());
    let mut counts: HashMap<i64, i64> = HashMap::new();
    for i in vals.iter() {
        if counts.contains_key(&i) {
            counts.insert(*i, counts[i]+1);
        } else {
            counts.insert(*i, 1);
        }
    }

    println!("Got {:#?} map", counts);

    let mut x:i64 = 0;
    let mut y:i64 = 0;
    let mut z:i64 = 0;
    counts.insert(0,0);

    for i in counts.keys() {
        (x,y,z)=three_largest(*i, x,y,z, &counts)
    }    
    let toreturn = x*y*z;
    println!("Got p1 {} *{} *{}  = {} ", x,y,z,toreturn);
    toreturn
}

#[allow(dead_code)]
pub fn part2(input: &str) -> i64 {
    // let mut dial = Dial::new();
    // let mut lines: Vec<String> = Vec::new();
    let vals = input::rows_to_ints(input);
    println!("Got {} ints", &vals.len());
    let mut counts: HashMap<i64, i64> = HashMap::new();
    for i in vals.iter() {
        if counts.contains_key(&i) {
            counts.insert(*i, counts[i]+1);
        } else {
            counts.insert(*i, 1);
        }
    }

    println!("Got {:#?} map", counts);

    let mut x:i64 = i64::MAX/16;
    let mut y:i64 = i64::MAX/16;
    let mut z:i64 = i64::MAX/16;
    counts.insert(i64::MAX/16,i64::MAX/16);

    for i in counts.keys() {
        (x,y,z)=three_smallest(*i, x,y,z, &counts)
    }    
    let toreturn = x*y*z;
    println!("Got p1 {} *{} *{}  = {} ", x,y,z,toreturn);
    toreturn
}



#[allow(dead_code)]
pub fn tokenize(input: &str) -> VecDeque<String> {
    // Break input into relevant tokens, ignoring formatting chars.
    let mut toreturn = Vec::new();
    let mut worklist = input;
    
    let re_token = Regex::new(r"^([a-zA-Z0-9]+)").unwrap();
    let re_noise = Regex::new(r"^([^a-zA-Z0-9]+)").unwrap();

    while worklist.len() > 0 {
        match re_token.find(worklist) {
            None => {
                let to_discard = re_noise.find(worklist).unwrap().as_str();
                worklist = &worklist[to_discard.len()..];
            }
            Some(tok) => {
                let eat = tok.as_str();
                worklist = &worklist[eat.len()..];
                toreturn.push(eat.to_string());
                // println!("Eating {}", eat);
            }
        }
    }
    return VecDeque::from(toreturn)
    
}

#[cfg(test)]
mod tests {
    // Run these tests using:
    // $ cargo test --package adventurs --bin adventurs -- y2026::d9::tests --nocapture

    use super::*;
    use crate::input;

    #[test]
    fn test_from_line() {
        let dial: Dial = Dial { 
            pos: 50, 
            count_land_on:0,
            count_pass: 0,
        };
        assert_eq!(0, dial.count_land_on);
    }

    #[test]
    fn test_apply() {
        let mut dial: Dial = Dial { 
            pos: 50, 
            count_land_on: 0,
            count_pass:0,
        };
        dial.apply_right_turn(50);
        
        assert_eq!(0, dial.count_pass);
        assert_eq!(1, dial.count_land_on);
        assert_eq!(0, dial.pos);

        dial.apply_right_turn(1000);
        assert_eq!(9, dial.count_pass);
        assert_eq!(2, dial.count_land_on);
        assert_eq!(0, dial.pos);
/*
        dial.apply_left_turn(50);
        assert_eq!(9, dial.count_pass);
        assert_eq!(2, dial.count_land_on);
        assert_eq!(50, dial.pos);
        dial.apply_left_turn(50);
        assert_eq!(9, dial.count_pass);
        assert_eq!(3, dial.count_land_on);
        assert_eq!(0, dial.pos);
         */
    }
   
    
    #[test]
    fn test_p1p2() {
        // Try non-seperate tests.
        // Run as: 
        // cargo test --package adventurs --bin adventurs -- y2026::d9::tests --nocapture
        {
            let pbuf = input::get_input("2026_d1_sample.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();
            let actual = part1(&content);
            assert_eq!(actual, 186276); // p1 sample
        }
        {
            let pbuf = input::get_input("2026_d1.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();
            let actual = part1(&content);
            assert_eq!(actual, 329571312); // p1 skarp
        }
        {
            let pbuf = input::get_input("2026_d1_sample.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();
            let actual = part2(&content);
            assert_eq!(actual, 193050); // p2 sample
        }
        {
            let pbuf = input::get_input("2026_d1.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();
            let actual = part2(&content);
            
            assert_eq!(actual, 158870400); // p2 skarp
        }
    }
}
