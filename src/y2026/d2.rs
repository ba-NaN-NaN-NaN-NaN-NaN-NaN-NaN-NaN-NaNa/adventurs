use std::{collections::{HashMap, VecDeque}, ops::Index};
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
pub struct Robot {
    pos: char,
    steps_taken: i64,
}



#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct LongRobot {
    pos: char,
    steps_taken: i64,
    positions_left: HashMap<char, i64>,
}



#[allow(dead_code)]
impl Robot {
    fn new() -> Robot {
        return Robot {
            pos: 'r',
            steps_taken: 0,
        }
    }


    fn apply_step(&mut self, dst: char) {
        self.steps_taken += distance(self.pos, dst);
        self.pos = dst
    }

    fn apply_steps(&mut self, steps: &String) {
        for ch in steps.chars() {
            self.apply_step(ch);
        }
    }
}




#[allow(dead_code)]
impl LongRobot {
    fn new(total_path: &str) -> LongRobot {


        let mut toreturn = LongRobot {
            pos: 'r',
            steps_taken: 0,
            positions_left: HashMap::new(),
        };
        for ch in total_path.chars() {
            if toreturn.positions_left.contains_key(&ch) {
                toreturn.positions_left.insert(ch, toreturn.positions_left[&ch]+1);
            } else {
                toreturn.positions_left.insert(ch, 1);
            }
        }

        toreturn
    }

    fn apply_step(&mut self, dst: char) {
        let dst_possible_count = *self.positions_left.get(&dst).unwrap();
        if dst_possible_count < 1 {
            panic!("trying to go to {} but not possible, have {:#?}", dst, self.positions_left)
        }
        self.steps_taken += distance(self.pos, dst);
        self.pos = dst;
        self.positions_left.insert(dst, dst_possible_count-1);
    }

    fn apply_steps(&mut self, steps: &String) {
        for ch in steps.chars() {
            self.apply_step(ch);
        }
    }

    fn best_next_step(&self) -> (char, i64) {
        let (mut cand_char, mut cand_dist) = ('x', 0);

        for ch in self.positions_left.keys() {
            if self.positions_left[ch] > 0 {
                let dist = distance(self.pos, *ch);
                if dist > cand_dist {
                    cand_char = *ch;
                    cand_dist = dist;
                }
            }
        }

        (cand_char, cand_dist)
    }
}


#[allow(dead_code)]
fn distance(src: char, dst: char) -> i64 {
    if src == dst {
        return 6
    }
    let waypoints = "roygbvroygbv".to_ascii_lowercase();
    let src_pos = match waypoints.find(src) {
        Some(n) => n,
        _ => { panic!("fdsh")}
    };

    let (_,path_forward) = waypoints.split_at(src_pos);
    let dst_pos = match path_forward.find(dst)  {
        Some(n) => n,
        _ => { panic!("fdsh with dst '{}' and path_forward '{}'", dst, path_forward)}
    };
    dst_pos as i64
}

#[allow(dead_code)]
pub fn part1(input: &str) -> i64 {
    let mut robot = Robot::new();
    robot.apply_steps(&input.to_owned());
    robot.steps_taken
}

#[allow(dead_code)]
pub fn part2(input: &str) -> i64 {
    let mut robot = LongRobot::new(input);
    let (mut next_step, _) = robot.best_next_step();
    while next_step != 'x' {
        robot.apply_step(next_step);
        (next_step,_) = robot.best_next_step();
    }
    
    robot.steps_taken
}




#[cfg(test)]
mod tests {
    // Run these tests using:
    // $ cargo test --package adventurs --bin adventurs -- y2026::d9::tests --nocapture

    use super::*;
    use crate::input;

    #[test]
    fn test_single_steps() {
        // roygbvroygbv
        assert_eq!(6, distance('r','r'));
        assert_eq!(1, distance('v','r'));
        assert_eq!(5, distance('r','v'));
    }

    #[test]
    fn test_part2_sample() {
        let mut long_robot = LongRobot::new("rybryb");
        println!("test_part2_sample() built long robot {:#?}", long_robot);

        let (next_step, _) = long_robot.best_next_step();
        long_robot.apply_step(next_step);
        assert_eq!(next_step, 'r');

        let (next_step, _) = long_robot.best_next_step();
        long_robot.apply_step(next_step);
        assert_eq!(next_step, 'r');

        let (next_step, _) = long_robot.best_next_step();
        long_robot.apply_step(next_step);
        assert_eq!(next_step, 'b');

        let (next_step, _) = long_robot.best_next_step();
        long_robot.apply_step(next_step);
        assert_eq!(next_step, 'b');

        let (next_step, _) = long_robot.best_next_step();
        long_robot.apply_step(next_step);
        assert_eq!(next_step, 'y');

        let (next_step, _) = long_robot.best_next_step();
        long_robot.apply_step(next_step);
        assert_eq!(next_step, 'y');

        assert_eq!(32, long_robot.steps_taken);

    }

    
    #[test]
    fn test_p1p2() {
        // Try non-seperate tests.
        // Run as: 
        // cargo test --package adventurs --bin adventurs -- y2026::d9::tests --nocapture
        {
            assert_eq!(part1("roygbv"), 11); // p1 sample
            assert_eq!(part1("vbgyor"), 30); // p1 sample
            assert_eq!(part1("vvvvvv"), 35); // p1 sample
        }
        {
            let pbuf = input::get_input("2026_d2.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();
            let actual = part1(&content.trim());
            assert_eq!(actual, 3686); // p1 skarp
        }
        {
            assert_eq!(part2("rybryb"), 32); // p2 sample
            assert_eq!(part2("vrvbvg"), 33); // p2 sample
            assert_eq!(part2("groovyyoyo"), 55); // p2 sample
            assert_eq!(part2("roygbvroygbvroygbv"), 103); // p2 sample
        }
        {
            let pbuf = input::get_input("2026_d2.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();
            let actual = part2(&content.trim());
            assert_eq!(actual, 5995); // p2 skarp
        }
    }
}
