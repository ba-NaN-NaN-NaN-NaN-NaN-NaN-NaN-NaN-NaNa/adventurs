use std::char::{self, ToLowercase};
use std::cmp::Ordering;
use std::string::ParseError;
use std::{collections::HashSet, hash::Hash, collections::HashMap};
use std::collections::VecDeque;
use crate::{grids::basic2d::{self, Grid2d, GridDirs8}, input};
use std::num;
use std::fmt;

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub enum Instruction {
    Absolute { id: String, coord: Coord2D },
    Relative { id: String, row_delta: i64, col_delta: i64, origin: String },
    Between { id: String, ref_a: String, ref_b: String},
}
use regex::bytes::NoExpand;
use regex::Regex;

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub struct Coord2D {
    row_nr: i64,
    col_nr: i64,
}

pub fn abs(i: i64) -> i64 {
    if i < 0 {
        -i
    } else {
        i
    }
}

impl Coord2D {
    pub fn from_line(s: &str) -> (String, Coord2D) {
        if let Some(found) = RE_GUESS.captures(s) {
            let id = &found[1];
            let row_nr_str = &found[2];
            let col_nr_str = &found[3];
            let row_nr = i64::from_str_radix(row_nr_str, 10).unwrap();
            let col_nr = i64::from_str_radix(col_nr_str, 10).unwrap();
            return (id.to_owned(), Coord2D { row_nr: row_nr, col_nr: col_nr })
        };
        panic!("failed to parse Coord2D from line '{}'", s);
    }
}

use lazy_static::lazy_static;
lazy_static! {
    static ref RE_ABSOLUTE:Regex = Regex::new(r"^([A-Z]+) is at (\d+),(\d+)$").unwrap();
    static ref RE_GUESS:Regex = Regex::new(r"^([A-Z]+) guess is ([+-]?\d+),([+-]?\d+)$").unwrap();
    static ref RE_RELATIVE:Regex = Regex::new(r"^([A-Z]+) is ([+-]?\d+),([+-]?\d+) from ([A-Z]+)$").unwrap();
    static ref RE_BETWEEN:Regex = Regex::new(r"^([A-Z]+) is between ([A-Z]+) and ([A-Z]+)$").unwrap();
}

impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let applied = match self {
            Instruction::Absolute {id, coord} => {
                write!(f,"{} is at {},{}", id, coord.row_nr, coord.col_nr);
            },
            Instruction::Between { id, ref_a, ref_b } => {
                write!(f,"{} is between {} and {}", id, ref_a, ref_b);
            },
            Instruction::Relative { id, row_delta, col_delta, origin } => {
                write!(f,"{} is {},{} from {}", id, row_delta, col_delta, origin);
            }
        };
        Ok(())
    }
}
impl Instruction {
    pub fn from_str(s: &str) -> Instruction {
        let content = s.trim(); // strip_prefix("[").unwrap().strip_suffix("]").unwrap();
        if let Some(found) = RE_ABSOLUTE.captures(content) {
            let id = &found[1];
            let row_nr_str = &found[2];
            let col_nr_str = &found[3];
            let row_nr = i64::from_str_radix(row_nr_str, 10).unwrap();
            let col_nr = i64::from_str_radix(col_nr_str, 10).unwrap();
            return Instruction::Absolute { id:id.to_string(), 
                coord: Coord2D { row_nr: row_nr, col_nr: col_nr }
            }
        }
        if let Some(found) = RE_BETWEEN.captures(content) {
            let id = &found[1];
            let ref_a = &found[2];
                        let ref_b = &found[3];
            return Instruction::Between { id:id.to_string(), ref_a: ref_a.to_string(), ref_b:ref_b.to_string() }
        }
        if let Some(found) = RE_RELATIVE.captures(content) {
            let id = &found[1];
            let row_nr_str = &found[2];
            let col_nr_str = &found[3];
            let origin = &found[4];
            let row_delta = i64::from_str_radix(row_nr_str, 10).unwrap();
            let col_delta = i64::from_str_radix(col_nr_str, 10).unwrap();
            return Instruction::Relative { id:id.to_string(), row_delta: row_delta, col_delta: col_delta, origin:origin.to_string() }
        }


        panic!("Can not parse '{}' as location.", content);
    }

    pub fn get_id(&self) -> String {
        match self {
            Instruction::Absolute { id, coord }=> { id.clone() },
            Instruction::Between { id,ref_a,ref_b }=> { id.clone() },
            Instruction::Relative { id, row_delta, col_delta, origin } => { id.clone() },
        }
    }

    pub fn current_location_theory(&self, known: &HashMap<String, Instruction>, guesses: &HashMap<String, Instruction>) -> Coord2D {
        let self_id = self.get_id();
        if let Some(loc) = known.get(&self_id) {
            match loc {
                Instruction::Absolute { id, coord } => { coord.clone() },
                _ => { panic!("entry in known locs is not absoluate, got {}", loc)}
            }
        } else if let Some(loc) = guesses.get(&self_id) {
            match loc {
                Instruction::Absolute { id, coord } => { coord.clone() },
                _ => { panic!("entry in guesses locs is not absoluate, got {}", loc)}
            }
        } else {
            panic!("{} not in known or guesses??", self_id)
        }
    }

    pub fn error(&self, known: &HashMap<String, Instruction>, guesses: &HashMap<String, Instruction>) -> i64 {
        // Calculate location from expression, compare to current guess.
        if known.contains_key(&self.get_id()) {
            if guesses.contains_key(&self.get_id()) {
                // 
                panic!("{} in both known and guesses", self.get_id());
            } else {
                return 0
            }            
        }

        let err = match self {
            Instruction::Absolute { id, coord } => { 
                // We can't conclude any error from just an absolute statement.
                0
            },
            Instruction::Between { id,ref_a,ref_b } => {
                let current_location_theory = self.current_location_theory(known, guesses);

                let ref_a_location_theory = match known.get(ref_a) {
                    Some(loc_a) => {
                        loc_a.current_location_theory(known, guesses)
                    }
                    _ => match guesses.get(ref_a) {
                        Some(loc_a) => {
                            loc_a.current_location_theory(known, guesses)
                        },
                        _ => {panic!("Could not look up ref_a in known/guesses")}
                    }
                };

                let ref_b_location_theory = match known.get(ref_b) {
                    Some(loc_b) => {
                        loc_b.current_location_theory(known, guesses)
                    }
                    _ => match guesses.get(ref_b) {
                        Some(loc_b) => {
                            loc_b.current_location_theory(known, guesses)
                        },
                        _ => {panic!("Could not look up ref_b in known/guesses")}
                    }
                };

                let row = (ref_a_location_theory.row_nr + ref_b_location_theory.row_nr)/2;
                let col = (ref_a_location_theory.col_nr + ref_b_location_theory.col_nr)/2;

                let mut row_err = row - current_location_theory.row_nr;
                let mut col_err = col - current_location_theory.col_nr;
                if row_err < 0 { row_err = -row_err};
                if col_err < 0 { col_err = -col_err};

                row_err + col_err
            },
            Instruction::Relative { id, row_delta, col_delta, origin } => { 
                let current_location_theory = self.current_location_theory(&known, &guesses);

                let origin_location_theory = match known.get(origin) {
                    Some(loc_origin) => {
                        loc_origin.current_location_theory(known, guesses)
                    }
                    _ => match guesses.get(origin) {
                        Some(loc_origin) => {
                            loc_origin.current_location_theory(known, guesses)
                        },
                        _ => {panic!("Could not look up origin in known/guesses")}
                    }
                };

                let row = origin_location_theory.row_nr + row_delta;
                let col = origin_location_theory.col_nr + col_delta;

                let mut row_err = row - current_location_theory.row_nr;
                let mut col_err = col - current_location_theory.col_nr;
                if row_err < 0 { row_err = -row_err};
                if col_err < 0 { col_err = -col_err};

                row_err + col_err

            },
        };      

        err*err
    }


    pub fn eval(&self, coords: &HashMap<String, Coord2D>) -> Coord2D {
        // Calculate location from expression.
        match self {
            Instruction::Absolute { id, coord } => { 
                coord.clone()
            },
            Instruction::Between { id,ref_a,ref_b } => {
                let maybe_a = coords.get(ref_a).cloned();
                if maybe_a == None {
                    panic!("Coords {:?} does not have ref_a {} for instruction {}", coords, ref_a, self);
                }
                let loc_a = maybe_a.unwrap();
                let loc_b = coords.get(ref_b).cloned().unwrap();
                Coord2D {
                    col_nr: (loc_a.col_nr+loc_b.col_nr)/2,
                    row_nr: (loc_a.row_nr+loc_b.row_nr)/2,
                }
            },
            Instruction::Relative { id, row_delta, col_delta, origin } => { 
                let loc_origin = coords.get(origin).cloned().unwrap();
                Coord2D {
                    col_nr: (loc_origin.col_nr+col_delta)/2,
                    row_nr: (loc_origin.row_nr+row_delta)/2,
                }
            },
        }
    }


    pub fn guess_missing(&self, coords : &mut HashMap<String, Coord2D>) {
        match self {
            Instruction::Absolute { id, coord } => {
                if !coords.contains_key(id) {
                    coords.insert(id.clone(), Coord2D { row_nr: 15000, col_nr:15000 });
                } 
            },
            Instruction::Between { id, ref_a, ref_b } => {
                if !coords.contains_key(id) {
                    coords.insert(id.clone(), Coord2D { row_nr: 15000, col_nr:15000 });
                } 
                if !coords.contains_key(ref_a) {
                    coords.insert(ref_a.clone(), Coord2D { row_nr: 15000, col_nr:15000 });
                } 
                if !coords.contains_key(ref_b) {
                    coords.insert(ref_b.clone(), Coord2D { row_nr: 15000, col_nr:15000 });
                } 
            },
            Instruction::Relative { id, row_delta, col_delta, origin } => {
                if !coords.contains_key(id) {
                    coords.insert(id.clone(), Coord2D { row_nr: 15000, col_nr:15000 });
                } 
                if !coords.contains_key(origin) {
                    coords.insert(origin.clone(), Coord2D { row_nr: 15000, col_nr:15000 });
                } 

            },
        }
    }

    pub fn is_fully_resolved(&self, known_coords: &HashMap<String, Coord2D>) -> bool {
        // True if all IDs we refer to exist in known_coords.
        // False if any is missing.
        // Panics if there is a verifiable discrepancy.
        match self {
            Instruction::Absolute { id, coord } => {
                return known_coords.contains_key(id);
            },
            Instruction::Between { id, ref_a, ref_b } => {
                if !known_coords.contains_key(id) || !known_coords.contains_key(ref_a) || !known_coords.contains_key(ref_b) {
                    return false
                }

                let node_a = known_coords.get(ref_a).unwrap();
                let node_b = known_coords.get(ref_b).unwrap();
                let node_self = known_coords.get(id).unwrap();

                let expected_col = node_self.col_nr;
                let expected_row = node_self.row_nr;

                let actual_row = (node_a.row_nr + node_b.row_nr)/2;
                let actual_col = (node_a.col_nr + node_b.col_nr)/2;

                if expected_row != actual_row {
                    panic!("fdlkjh")
                }
                if expected_col != actual_col {
                    panic!("fdlkjh")
                }
                return true                    
            },
            Instruction::Relative { id, row_delta, col_delta, origin } => {
                if !known_coords.contains_key(id) || !known_coords.contains_key(origin) {
                    return false
                }

                let node_self = known_coords.get(id).unwrap();
                let expected_col = node_self.col_nr;
                let expected_row = node_self.row_nr;

                let node_origin = known_coords.get(origin).unwrap();
                let actual_row = node_origin.row_nr + row_delta;
                let actual_col = node_origin.col_nr + col_delta;
                
                if expected_row != actual_row {
                    panic!("fdlkjh")
                }
                if expected_col != actual_col {
                    panic!("fdlkjh")
                }
                return true
            },
        }
    }

    fn format_with_questions(&self, coords: &HashMap<String, Coord2D>) -> String {
        let mut toreturn ="".to_string();

        match self {
            Instruction::Absolute { id, coord } => {
                let coord = coords.get(id);
                if let Some(c) = coord {
                    toreturn += &format!("{}@({},{})", id, c.row_nr, c.col_nr).to_string();
                } else {
                    toreturn += &format!("{}@(?,?)", id).to_string();
                }
            },
            Instruction::Between { id, ref_a, ref_b } => {
                toreturn += &format!("{}@(", id).to_string();
                if let Some(a) = coords.get(ref_a) {
                    toreturn += &format!("({},{}) +", a.row_nr, a.col_nr)
                } else {
                    toreturn += &format!("(?,?) +")
                }
                if let Some(b) = coords.get(ref_b) {
                    toreturn += &format!("({},{}))/2", b.row_nr, b.col_nr)
                } else {
                    toreturn += &format!("(?,?))/2")
                }
            },
            Instruction::Relative { id, row_delta, col_delta, origin } => {
                toreturn += &format!("{}@(", id).to_string();
                if let Some(o) = coords.get(origin) {
                    toreturn += &format!("({},{}) + ", o.row_nr, o.col_nr)
                } else {
                    toreturn += &format!("(?,?) + ")
                }

                toreturn += &format!("({},{})", row_delta, col_delta)
            }

        }
        toreturn
    }
}


/*
#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct Day7 {
    patterns: Vec<BarCode>,
}
 */

#[derive(Clone, PartialEq, Eq, Debug)]
#[allow(dead_code)]
pub struct ShovelMap {
    instructions: HashMap<String, Instruction>,
    resolved: HashMap<String, Coord2D>,
    guesses: HashMap<String, Coord2D>,
    location_ids: HashSet<String>,
    positions: HashSet<Coord2D>,
}

impl ShovelMap {
    pub fn from_lines(content: &str) -> ShovelMap {
        let mut instructions: HashMap<String, Instruction> = HashMap::new();
        let mut location_ids: HashSet<String> = HashSet::new();
        let lines = content.split("\n");
        for line in lines {
            let trimmed = line.trim();
            if trimmed.len() == 0 {
                continue;
            }

            let instr = Instruction::from_str(line);
            location_ids.insert(instr.get_id());
            instructions.insert(instr.get_id(), instr);
        }
        
        ShovelMap {
            instructions:instructions,
            resolved:HashMap::new(),
            guesses:HashMap::new(),
            location_ids:location_ids,
            positions:HashSet::new(),
        }
    }

    pub fn get_tile_char(&self, pos: Coord2D) -> char {
        if self.positions.contains(&pos) {
            '#' 
        } else {
            '.'
        }
    }

    pub fn lookup(&mut self, id:&String) -> Option<Coord2D> {
        if let Some(found ) = self.resolved.get(id) {
            self.positions.insert(found.clone());
                /*

            match found {
                Location::Absolute { id, row_nr, col_nr } => {
                    self.positions.insert((*row_nr, *col_nr));
                    let toreturn = Coord2D {
                        col_nr: *col_nr,
                        row_nr: *row_nr,
                    };
                    return Some(toreturn)
                },
                 
                Coord2D => {found},
                _ => { panic!("Why is a non-abs in resolved, got {}", found)}
                }
                */
        }

        if let Some(found ) = self.instructions.get(id).cloned() {
            match found {
                Instruction::Absolute { id, coord } => {
                    //return (*row_nr, *col_nr)
                    
                    let new_abs = Instruction::Absolute { 
                        id:id.clone(),
                        coord:coord.clone(),
                    };
                    // println!("Resolved an absolute, {} -> {}", id, new_abs);
                    self.positions.insert(coord.clone());
                    self.resolved.insert(id.clone(), coord);
                },

                Instruction::Between { id, ref_a, ref_b } => {
                    let maybe_abs_a = self.lookup(&ref_a);
                    if maybe_abs_a == None {
                        return None
                        // panic!("Ref a for {} is none", id.clone());
                    }
                    let maybe_abs_b = self.lookup(&ref_b);
                    if maybe_abs_b == None {
                        return None
                        // panic!("Ref b for {} is none", id.clone());
                    }

                    let abs_a = maybe_abs_a.unwrap();
                    let abs_b = maybe_abs_b.unwrap();
                    let new_col_nr =(abs_a.col_nr + abs_b.col_nr)/2;
                    let new_row_nr =(abs_a.row_nr + abs_b.row_nr)/2;
                    let new_coord = Coord2D { row_nr: new_row_nr, col_nr: new_col_nr };
                    let new_abs = Instruction::Absolute { 
                        id:id.clone(),
                        coord: new_coord.clone(),
                    };
                    // println!("Resolved a between, {} -> {}", id, new_abs);                    
                    self.positions.insert(new_coord.clone());
                    self.resolved.insert(id.clone(), new_coord);
                }

                Instruction::Relative { id, row_delta, col_delta, origin } => {
                    let origin = self.lookup(&origin.clone());

                    match origin {
                        Some(Coord2D {
                            row_nr: row_of_ref,
                            col_nr: col_of_ref,
                        }) => {
                            let row_nr = row_of_ref + row_delta;
                            let col_nr = col_of_ref + col_delta;
                            let new_coord = Coord2D {
                                row_nr,
                                col_nr,
                            };
                            let abs = Instruction::Absolute { 
                                id: id.clone(), 
                                coord: new_coord.clone(),
                            };
                            // println!("Resolved a relative, {} -> {}", id, abs);
                            self.positions.insert(new_coord.clone());
                            self.resolved.insert(id.clone(), new_coord);
                        },
                        _ => { 
                            // We are relative to a node that can not be determined.
                            // panic!("no origin for {}", id)
                        }
                    }
                }
            }
        }

        match self.resolved.get(id) {
            Some(coord ) => {
                Some(coord.clone())
            },
            _ => { 
                None
            }
        }
    }

    pub fn part1(&mut self) -> Coord2D {
        let res= self.lookup(&"SHOVEL".to_string());
        res.unwrap()
    }

    pub fn part2_nope(&mut self) -> Coord2D {
        let ids = self.location_ids.clone();
        for id in ids.iter() {
            self.lookup(id);
        };

        println!("Part 2 determined {} absolute positions {:?}", self.positions.len(), self.positions);

        for id in ids.iter() {
            if let Some(loc) = self.lookup(id) {
                // let loc = self.lookup(id).unwrap();
                
                let row_nr = loc.row_nr;
                let col_nr = loc.col_nr;
                let mut surroundings: String = "".to_string();
                /*
                surroundings += &format!("{}{}{}{}{}\n", self.get_tile_char((row_nr-2, col_nr-2)), self.get_tile_char((row_nr-2, col_nr-1)), self.get_tile_char((row_nr-2, col_nr+0)), self.get_tile_char((row_nr-2, col_nr+1)), self.get_tile_char((row_nr-2, col_nr+2))).to_string();
                surroundings += &format!("{}{}{}{}{}\n", self.get_tile_char((row_nr-1, col_nr-2)), self.get_tile_char((row_nr-1, col_nr-1)), self.get_tile_char((row_nr-1, col_nr+0)), self.get_tile_char((row_nr-1, col_nr+1)), self.get_tile_char((row_nr-1, col_nr+2))).to_string();
                surroundings += &format!("{}{}{}{}{}\n", self.get_tile_char((row_nr+0, col_nr-2)), self.get_tile_char((row_nr+0, col_nr-1)), self.get_tile_char((row_nr+0, col_nr+0)), self.get_tile_char((row_nr+0, col_nr+1)), self.get_tile_char((row_nr+0, col_nr+2))).to_string();
                surroundings += &format!("{}{}{}{}{}\n", self.get_tile_char((row_nr+1, col_nr-2)), self.get_tile_char((row_nr+1, col_nr-1)), self.get_tile_char((row_nr+1, col_nr+0)), self.get_tile_char((row_nr+1, col_nr+1)), self.get_tile_char((row_nr+1, col_nr+2))).to_string();
                surroundings += &format!("{}{}{}{}{}",   self.get_tile_char((row_nr+2, col_nr-2)), self.get_tile_char((row_nr+2, col_nr-1)), self.get_tile_char((row_nr+2, col_nr+0)), self.get_tile_char((row_nr+2, col_nr+1)), self.get_tile_char((row_nr+2, col_nr+2))).to_string();
 */
                if surroundings.contains("#.#") {
                    println!("For {} at ({},{})", id ,loc.row_nr,loc.col_nr);
                    println!("{}", surroundings);
                }
            }
        };

        for id in ids.iter() {
            if let Some(loc) = self.lookup(id) {
                // println!("<circle cx=\"{}\" cy=\"{}\" r=\"10\" fill=\"red\" />", loc.0, loc.1);
            }
        }
        Coord2D { row_nr: 0, col_nr: 0 }
    }
    
    pub fn part2_nope2(&mut self) -> (i64, i64) {
        let ids = self.location_ids.clone();
        for id in ids.iter() {
            self.lookup(id);
        };

        for (id, instructions) in self.instructions.iter() {
            // let err = instructions.error(&self.resolved, &self.guesses);
        }

        for id in ids.iter() {
            if let Some(loc) = self.lookup(id) {
                // println!("<circle cx=\"{}\" cy=\"{}\" r=\"10\" fill=\"red\" />", loc.0, loc.1);
            }
        }
        (0,0)
    }

    pub fn part2_nop3(&mut self) -> (i64, i64) {
        // Reached no improvement while still leaving various at (15k,15k). Too shallow gradient?
        let pbuf = input::get_input("2026_d7_coords.txt").unwrap();
        let coord_lines = input::readstring(&pbuf).unwrap();

        let mut coords : HashMap<String, Coord2D> = HashMap::new();
        for line in coord_lines.split("\n") {
            let to_parse = line.trim();
            if to_parse.len() == 0 {
                continue;
            }

            let (id, coord) = Coord2D::from_line(to_parse);
            println!("Parsed {} guessed at {:?}", id, coord);
            coords.insert(id, coord);
        }

        for (marker, instr) in self.instructions.iter() {
            // instr.guess_missing(&mut coords);
        }

        println!("Coords are now {:?}", coords);

        for _ in 0..10 {
            coords = self.guess_better_coords(coords);
        }

        ShovelMap::write_new_coords(coords);

        (0,0)
    }


    pub fn attempt_resolve(instructions_to_disambig :Vec<Instruction>, disambig_coords: HashMap<String, Coord2D>) -> (Vec<Instruction>, HashMap<String, Coord2D>) {
        // Remove any instructions where all operators are known and placed in disambig_coords.
        let mut instructions_to_return:Vec<Instruction> = Vec::new();
        let mut coords_to_return = disambig_coords.clone();
        for instr in instructions_to_disambig.iter() {
            if instr.is_fully_resolved(&coords_to_return) {
                continue;
            }

            match instr {
                Instruction::Absolute { id, coord } => {
                    coords_to_return.insert(id.to_string(), coord.clone());
                },
                Instruction::Relative { id, row_delta, col_delta, origin } => {
                    if coords_to_return.contains_key(origin) {
                        // We can calculate the expression, giving us a new node.
                        let origin_node = coords_to_return.get(origin).unwrap();

                        let new_coord= Coord2D { 
                            col_nr: origin_node.col_nr + col_delta,
                            row_nr: origin_node.row_nr + row_delta,
                        };
                        println!("Deriving {} as {:?} from instruction {}, with origin={:?}", id, new_coord, instr, origin_node);
                        coords_to_return.insert(id.to_string(), new_coord);
                    }
                    if coords_to_return.contains_key(id) {
                        // Reverse can be calculated. Add a reverse instruction, let it be resolved next time.
                        let reverse_relative = Instruction::Relative { 
                            id: origin.to_string(), row_delta: -row_delta, col_delta: -col_delta, origin: id.to_string(),
                        };
                        println!("Pushing reverse relative for later {}", reverse_relative);
                        instructions_to_return.push(reverse_relative);
                    }
                },
                Instruction::Between { id, ref_a, ref_b } => {
                    let maybe_self = disambig_coords.get(id).clone();
                    let maybe_ref_a = disambig_coords.get(ref_a).clone();
                    let maybe_ref_b = disambig_coords.get(ref_b).clone();

                    if maybe_ref_a != None && maybe_ref_b != None {
                        // We can derive self.
                        let ref_a = maybe_ref_a.unwrap();
                        let ref_b = maybe_ref_b.unwrap();
                        let new_coord = Coord2D {
                            row_nr: (ref_a.row_nr+ref_b.row_nr)/2,
                            col_nr: (ref_a.col_nr+ref_b.col_nr)/2,
                        };
                        println!("Resolved '{}' as Instruction::Between, into {:?}", instr, new_coord);
                        coords_to_return.insert(id.to_string(), new_coord);
                    }
                    if maybe_self != None && maybe_ref_a != None {
                        // We can derive ref_b.
                        // A ---- self ---- B
                        let ref_a = maybe_ref_a.unwrap();
                        let ref_self = maybe_self.unwrap();
                        let delta_row = ref_self.row_nr - ref_a.row_nr;
                        let delta_col = ref_self.col_nr - ref_a.col_nr;

                        let b_row = ref_self.row_nr + delta_row;
                        let b_col = ref_self.col_nr + delta_col;
                        let new_b = Coord2D {
                            row_nr: b_row,
                            col_nr: b_col,
                        };
                        println!("Resolved ref_b as {:?} based on {:?} with a={:?}, self={:?}", new_b, instr, ref_a, ref_self);
                        coords_to_return.insert(ref_b.to_string(), new_b);
                    }
                    if maybe_self != None && maybe_ref_b != None {
                        // We can derive ref_a.
                        // A ---- self ---- B
                        let ref_b = maybe_ref_b.unwrap();
                        let ref_self = maybe_self.unwrap();
                        let delta_row = ref_self.row_nr - ref_b.row_nr;
                        let delta_col = ref_self.col_nr - ref_b.col_nr;

                        let a_row = ref_self.row_nr + delta_row;
                        let a_col = ref_self.col_nr + delta_col;
                        let new_a = Coord2D {
                            row_nr: a_row,
                            col_nr: a_col,
                        };
                        println!("Resolved ref_a as {:?} based on {:?} with b={:?}, self={:?}", new_a, instr, ref_a, ref_self);
                        coords_to_return.insert(ref_a.to_string(), new_a);
                    }
                }
                _ => {}
            };
            
            instructions_to_return.push(instr.clone());            
        }

        (instructions_to_return, coords_to_return)
    }

    pub fn part2(&mut self) -> (i64, i64) {
        // Attempt using rewritten expressions.
        // I.e. "A is between B and C"
        // where A,C is known, B can be determined unambiguously.
        let mut instructions_to_disambig :Vec<Instruction> = self.instructions.values().map(|i| i.clone()).collect();
        let mut disambig_coords: HashMap<String, Coord2D> = HashMap::new();
        let mut num_instr_before = instructions_to_disambig.len();
        let mut num_coords_before = disambig_coords.len();
        let mut num_instr_after = 0;
        let mut num_coords_after = 0;
                        
        for _ in 0..20 {
            num_instr_before = instructions_to_disambig.len();
            num_coords_before = disambig_coords.len();
            let (instr_after, coords_after) = ShovelMap::attempt_resolve(instructions_to_disambig, disambig_coords);
            num_instr_after = instr_after.len();
            num_coords_after = coords_after.len();
            println!("Went from {} instr, {} coords to {} instr, {} coords", num_instr_before, num_coords_before, num_instr_after, num_coords_after);

            instructions_to_disambig = instr_after;
            disambig_coords = coords_after;
        }

        for instr in instructions_to_disambig.iter() {
            println!("Rest = {:?}", instr.format_with_questions(&disambig_coords));
        }



        (0,0)
    }

    pub fn guess_better_coords(&self, coords: HashMap<String, Coord2D>) -> HashMap<String, Coord2D> {
        // Numeric random walk / space exploration
        let err_incoming = self.total_error(&coords);

        let mut toreturn = coords.clone();
        let mut err_toreturn = self.total_error(&toreturn);

        let mut challenger = coords.clone();

        let ids: Vec<String> = coords.keys().map(|s|s.clone()).collect();
        for id in ids {
            
            for delta in [-10000,-1000, -100, -10, -1,1,10,100,1000,10000] {
                let mut node = challenger.remove(&id).unwrap();
                node.col_nr += delta;
                challenger.insert(id.clone(), node);
                let err_challenger = self.total_error(&challenger);

                if err_challenger < err_toreturn {
                    let mut node = toreturn.remove(&id).unwrap();
                    node.col_nr = challenger.get(&id).unwrap().col_nr;
                    toreturn.insert(id.clone(), node);
                    err_toreturn = err_challenger
                } else {
                    // Restore challenger.
                    let mut node = challenger.remove(&id).unwrap();
                    node.col_nr -= delta;
                    challenger.insert(id.clone(), node);
                }
            }

            for delta in [-10000,-1000, -100, -10, -1,1,10,100,1000,10000] {
                let mut node = challenger.remove(&id).unwrap();
                node.row_nr += delta;
                challenger.insert(id.clone(), node);
                let err_challenger = self.total_error(&challenger);

                if err_challenger < err_toreturn {
                    let mut node = toreturn.remove(&id).unwrap();
                    node.row_nr = challenger.get(&id).unwrap().row_nr;
                    toreturn.insert(id.clone(), node);
                    err_toreturn = err_challenger
                } else {
                    // Restore challenger.
                    let mut node = challenger.remove(&id).unwrap();
                    node.row_nr -= delta;
                    challenger.insert(id.clone(), node);
                }
            }
        }

        if err_toreturn < err_incoming {
            println!("Went from total error {} -> {}, change of {}", err_incoming, err_toreturn, err_toreturn-err_incoming);
            toreturn
        } else {
            println!("No improvement!");
            coords
        }

        
    }

    pub fn total_error(&self, coords: &HashMap<String, Coord2D>) -> i64 {
        let mut toreturn = 0;
        for (id, instr) in self.instructions.iter() {
            let instruction_coord = instr.eval(coords);
            let coord = coords.get(id).unwrap();
            let err_one = abs(instruction_coord.col_nr - coord.col_nr) + abs(instruction_coord.row_nr - coord.row_nr);
            toreturn += err_one*err_one
            
        }
        toreturn
    }

    pub fn write_new_coords(coords: HashMap<String, Coord2D>) {
        let mut ids_to_write: Vec<String> = coords.keys().map(|k|k.clone()).collect();
        ids_to_write.sort();
        let mut to_write = "".to_string();
        for key in ids_to_write {
            let coord = coords.get(&key).unwrap();
            to_write += &format!("{} guess is {},{}\n", key, coord.row_nr, coord.col_nr).to_string();
        }

        std::fs::write("/tmp/2026_d7_coords_new.txt", to_write);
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
            let pbuf = input::get_input("2026_d7_sample.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();

            let mut day7 = ShovelMap::from_lines(&content);
            // println!("Got day7 {:#?}", day7);
            assert_eq!(day7.part1(), Coord2D { row_nr:10185,col_nr:13797}); // p1 sample
        }
        {
            let pbuf = input::get_input("2026_d7.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();

            let mut day7 = ShovelMap::from_lines(&content);
            assert_eq!(day7.part1(), Coord2D { row_nr:10364, col_nr:15127}); // p1 skarp
        }
        {
            let pbuf = input::get_input("2026_d7.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();

            let mut day7 = ShovelMap::from_lines(&content);

            assert_eq!(None, day7.lookup(&"CBGC".to_string()));

            assert_eq!(day7.part2(), (-1,0)); // p2 skarp

            // 123,456   <- NOT the answer.
        }
    }
}
