use std::char::{self, ToLowercase};
use std::string::ParseError;
use std::{collections::HashSet, hash::Hash};
use std::collections::VecDeque;
use crate::{grids::basic2d::{self, Grid2d, GridDirs8}, input};
use std::fmt;

use regex::Regex;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Literal {
    val: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Variable {
    id: String,
}


#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Value {
    Variable,
    IntLiteral(i64),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Operator {
    OpAdd,
    OpSub,
    OpGt,
    OpLt,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Stmt {
    SimpleStmt {
        left: Value, 
        op: Operator, 
        right: Value,
    },
    IfStmt {
        left: Value, 
        op: Operator, 
        right: Value, 
        if_left: Value,
        if_op: Operator, 
        if_right: Value,
    },
}

impl Operator {
    pub fn from_str(s: &str) -> Operator {
        match s {
            "+" => Operator::OpAdd,
            "-" => Operator::OpSub,
            "<" => Operator::OpLt,
            ">" => Operator::OpGt,
            _ => { panic!("kjfdh")}
        }
    }
}

impl Value {
    pub fn from_str(s: &str) -> Value {
        match s {
            "acc" => Value::Variable,
            _ => { 
                let n = i64::from_str_radix(s, 10).unwrap();
                Value::IntLiteral(n)
            }
        }
    }

    pub fn eval(&self, acc:i64) -> i64 {
        match self {
            Value::IntLiteral(n) => {*n},
            Value::Variable => acc,
        }
    }
}

use lazy_static::lazy_static;
lazy_static! {
    static ref RE_JUST_A: Regex = Regex::new(r"^acc = acc + (\d+) if acc < 460$").unwrap();
    static ref RE_MULT_A: Regex = Regex::new(r"^\*(\d)$").unwrap();
    static ref RE_DIV_A: Regex = Regex::new(r"^/(\d)$").unwrap();
    static ref RE_REPLACE: Regex = Regex::new(r"^(\d)->(\d)$").unwrap();
    static ref RE_OCT: Regex = Regex::new(r"^oct$").unwrap();
    static ref RE_BKSP: Regex = Regex::new(r"^bksp$").unwrap();

    static ref RE_SIMPLE_STMT: Regex = Regex::new(r"^acc = ([^ ]+) ([^ ]) ([^ ]+)$").unwrap();
    static ref RE_IF_STMT: Regex = Regex::new(r"^acc = ([^ ]+) ([^ ]) ([^ ]+) if ([^ ]+) ([^ ]) ([^ ]+)$").unwrap();
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let applied = match self {
            Value::Variable => {
                write!(f,"acc");
            },
            Value::IntLiteral(n) => {
                write!(f,"{}", n);
            },

        };
        Ok(())
    }
}

impl fmt::Display for Operator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let applied = match self {
            Operator::OpAdd => {write!(f,"+");},
            Operator::OpSub => {write!(f,"-");},
            Operator::OpLt => {write!(f,"<");},
            Operator::OpGt => {write!(f,">");},
        };
        Ok(())
    }
}

impl fmt::Display for Stmt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let applied = match self {
            Stmt::SimpleStmt {left,op ,right } => {
                write!(f,"acc = {} {} {}", left, op, right);
            },
            Stmt::IfStmt {left,op ,right, if_left: ifLeft,if_op: ifOp ,if_right: ifRight} => {
                write!(f,"acc = {} {} {} if {} {} {}", left, op, right, ifLeft,ifOp ,ifRight);
            },
        };
        Ok(())
    }
}
impl Stmt {
    pub fn from_str(s: &str) -> Stmt {
        let content = s.trim();

        if let Some(found) = RE_SIMPLE_STMT.captures(content) { 
            let left_str = &found[1];
            let op_str = &found[2];
            let right_str = &found[3];

            let left = Value::from_str(left_str);
            let op = Operator::from_str(op_str);
            let right = Value::from_str(right_str);

            return Stmt::SimpleStmt { left, op, right };
        }

        if let Some(found) = RE_IF_STMT.captures(content) { 
            let left_str = &found[1];
            let op_str = &found[2];
            let right_str = &found[3];
            let if_left_str = &found[4];
            let if_op_str = &found[5];
            let if_right_str = &found[6];

            let left = Value::from_str(left_str);
            let op = Operator::from_str(op_str);
            let right = Value::from_str(right_str);

            let if_left = Value::from_str(if_left_str);
            let if_op = Operator::from_str(if_op_str);
            let if_right = Value::from_str(if_right_str);

            return Stmt::IfStmt { left, op, right, if_left, if_op, if_right };
        };

        panic!("Can not parse '{}' as statement.", content);
    }

    fn eval(&self, acc: i64) -> i64 {
        match self {
            Stmt::IfStmt { left, op, right, if_left, if_op, if_right } => {
                let if_left_resolved = if_left.eval(acc);
                let if_right_resolved = if_right.eval(acc);
                let conditional_fulfilled = match if_op {
                    Operator::OpLt => { if_left_resolved < if_right_resolved },
                    Operator::OpGt => { if_left_resolved > if_right_resolved },
                    _ => panic!("lkjh"),
                };

                

                if conditional_fulfilled {
                    let left_resolved = left.eval(acc);
                    let right_resolved = right.eval(acc);
                    match op {
                        Operator::OpAdd => left_resolved + right_resolved,
                        Operator::OpSub => left_resolved - right_resolved,
                        _ => panic!("fdskh"),
                    }
                } else {
                    // Do nothing
                    acc
                }
                
            },
            Stmt::SimpleStmt { left, op, right } => {
                let left_resolved = left.eval(acc);
                let right_resolved = right.eval(acc);
                match op {
                    Operator::OpAdd => left_resolved + right_resolved,
                    Operator::OpSub => left_resolved - right_resolved,
                    _ => panic!("fdskh"),
                }
            },
        }
    }

    /*
    pub fn apply_to(&self, display:i64) -> Option<i64> {
        let applied = match self {
            Stmt::JustA(a) => {display*10 + a},
            Stmt::MultA(a) => {display*a},
            Stmt::DivA(a) => {display/a},
            Stmt::ReplAB(a,b) => {
                let as_str = display.to_string();
                let replaced = as_str.replace(&a.to_string(), &b.to_string());
                let back_to_i64 = i64::from_str_radix(&replaced, 10).unwrap();
                back_to_i64
            },
            Stmt::Oct => {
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
            Stmt::Bksp => {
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
 */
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
pub struct Day10 {
    patterns: Vec<BarCode>,
}
 */

#[derive(Clone, PartialEq, Eq, Debug)]
#[allow(dead_code)]
pub struct Software {
    acc: i64,
    statements: Vec<Stmt>,
}

impl Software {
    pub fn from_content(content: &str) -> Software {
        let mut statements: Vec<Stmt> = Vec::new();
        let trimmed = content.trim();
        let codes: Vec<&str> = trimmed.split("\n").map(|s| s).collect();
        // println!("Got frags {:#?}", frags);
        for line_of_code in codes {
            let line = line_of_code.trim();
            if line.len() == 0 { continue;}
            let stmt = Stmt::from_str(line_of_code);
statements.push(stmt);
        }
        Software {
            acc:0,
            statements: statements,
        }
    }
/*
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

     */

    pub fn run_statements(&mut self) {
        for stmt in self.statements.iter() {
            self.acc = stmt.eval(self.acc);
        }
    }

    pub fn part1(&mut self) -> i64 {
        self.acc = 2026;
        self.run_statements();
        self.acc
    }

    pub fn part2(&mut self) -> i64 {
        
        panic!("fkdsh")
    }
    

}




#[cfg(test)]
mod tests {
    // Run these tests using:
    // $ cargo test --package adventurs --bin adventurs -- y2025::d10::tests --nocapture

    

    use super::*;
    use crate::input;

    #[test]
    fn test_single_lines() {
        let button_div_2 = Stmt::from_str("acc = 4769 - acc if acc < 2385");
        assert_eq!("acc = 4769 - acc if acc < 2385", button_div_2.to_string());
        
    }

    #[test]
    fn test_p1p2() {
        // Try non-seperate tests.
        // Run as: 
        // cargo test --package adventurs --bin adventurs -- y2025::d10::tests --nocapture
        {
            let pbuf = input::get_input("2026_d10_sample.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();

            let mut day10 = Software::from_content(&content);
            // println!("Got day10 {:#?}", day10);
            assert_eq!(day10.part1(), 3545); // p1 sample
        }
        {
            let pbuf = input::get_input("2026_d10.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();

            let mut day10 = Software::from_content(&content);
            assert_eq!(day10.part1(), 15206733); // p1 skarp
        }

        {
            let pbuf = input::get_input("2026_d10_sample.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();
            let mut day10 = Software::from_content(&content);
            println!("Got day10 {:#?}", day10);
            assert_eq!(day10.part2(), 40); // p2 sample
        }
        {
            let pbuf = input::get_input("2026_d10.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();
            let mut day10 = Software::from_content(&content);
            assert_eq!(day10.part2(), -1); // p2 skarp
        }
    }
}
