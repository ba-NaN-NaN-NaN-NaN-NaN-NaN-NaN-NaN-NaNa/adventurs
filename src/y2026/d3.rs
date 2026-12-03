use std::char::ToLowercase;
use std::{collections::HashSet, hash::Hash};
use std::collections::VecDeque;
use crate::{grids::basic2d::{self, Grid2d, GridDirs8}, input};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Tile {
    Tree,
    Empty,
}

#[derive(Clone)]
#[allow(dead_code)]
pub struct Day3 {
    tiles: Vec<Vec<Tile>>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[allow(dead_code)]
pub struct AABB {
    col_left: usize,
    col_right: usize,
    row_upper: usize,
    row_lower: usize,
}

use std::fmt;

impl fmt::Debug for AABB {
fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "AABB {}-{} / {}|{}", self.col_left, self.col_right, self.row_lower, self.row_upper)
    }
}

impl AABB {
    pub fn new(col_a: usize, col_b: usize, row_a: usize, row_b:usize) -> Option<AABB> {
        if col_a == col_b {
            return None
        }

        if row_a == row_b {
            return None
        }

        let mut toreturn = AABB {
            col_left: col_a,
            col_right: col_b,
            row_lower: row_a,
            row_upper: row_b,
        };
        if toreturn.col_left > toreturn.col_right {
            (toreturn.col_left, toreturn.col_right) = (toreturn.col_right, toreturn.col_left)
        }
        if toreturn.row_lower > toreturn.row_upper {
            (toreturn.row_lower, toreturn.row_upper) = (toreturn.row_upper, toreturn.row_lower)
        }

        let width = toreturn.col_right - toreturn.col_left;
        let height = toreturn.row_upper - toreturn.row_lower;
        if width != height {
            println!("Rejecting {:?} due to non-squareness.", toreturn);
            return None
        }
        
        Some(toreturn)
    }
}

impl Day3 {
    pub fn from_lines(content: &str) -> Day3 {
        let mut tiles: Vec<Vec<Tile>> = Vec::new();

        for line in content.split("\n") {
            let trimmed = line.trim();
            if trimmed.len() == 0 {
                continue;
            }

            let mut cells: Vec<Tile> = trimmed.chars().map(|chr| 
                match chr {
                    '#' => Tile::Tree,
                    '.' => Tile::Empty,
                    _ => panic!("Trying to parse map for '#' or '.', got '{}'", chr)
                }
            ).collect();
            // cells.insert(0, -99);
            // cells.push(-99);

            // println!("line_to_intvec('{}')-> {:?}", line, cells);

            tiles.push(cells);

            
        }


        Day3 {
            tiles,
        }
    }

    pub fn tile_at(&self, row_nr: i64, col_nr: i64) -> Tile {

        let row_count = self.tiles.len() as i64;
        let col_count = self.tiles[0].len() as i64;

        if row_nr < 0  || row_nr >= row_count {
            return Tile::Empty
        }

        if col_nr < 0 || col_nr >= col_count {
            return Tile::Empty
        }

        self.tiles[row_nr as usize][col_nr as usize]
    }

    pub fn candidate_corner_cols(&self) -> HashSet<usize> {
        /*
         Every x coord that exists more than once on map.
         */

        let mut exists_once: HashSet<usize> = HashSet::new();
        let mut exists_twice_or_more: HashSet<usize> = HashSet::new();


        let row_count = self.tiles.len();
        let col_count = self.tiles[0].len();
        for row_nr in 0..row_count {
            for col_nr  in 0..col_count {
                if self.tile_at(row_nr as i64, col_nr as i64) == Tile::Tree {
                    if exists_once.contains(&col_nr) {
                        exists_twice_or_more.insert(col_nr);
                    }
                    exists_once.insert(col_nr);
                }
            }
        }   

        exists_twice_or_more
    }

    pub fn candidate_corner_rows(&self) -> HashSet<usize> {
        /*
         Every y coord that exists more than once on map.
         */

        let mut exists_once: HashSet<usize> = HashSet::new();
        let mut exists_twice_or_more: HashSet<usize> = HashSet::new();


        let row_count = self.tiles.len();
        let col_count = self.tiles[0].len();
        for row_nr in 0..row_count {
            for col_nr  in 0..col_count {
                if self.tile_at(row_nr as i64, col_nr as i64) == Tile::Tree {
                    if exists_once.contains(&row_nr) {
                        exists_twice_or_more.insert(row_nr);
                    }
                    exists_once.insert(row_nr);
                }
            }
        }   

        exists_twice_or_more
    }

    pub fn squares(&self) -> usize {
        let mut found:HashSet<AABB> = HashSet::new();
        let candidate_rows = self.candidate_corner_rows();
        let candidate_cols = self.candidate_corner_cols();

        for row_a in candidate_rows.iter() { 
            for row_b in candidate_rows.iter() {
                for col_a in candidate_cols.iter() { 
                    for col_b in candidate_cols.iter() {
                        if self.tile_at(*row_a as i64, *col_a as i64) == Tile::Tree {
                            // println!("Found single tree at ({},{})", col_a, row_a);
                        }
                        if self.tile_at(*row_a as i64, *col_a as i64) == Tile::Tree &&
                           self.tile_at(*row_b as i64, *col_a as i64) == Tile::Tree &&
                           self.tile_at(*row_a as i64, *col_b as i64) == Tile::Tree &&
                           self.tile_at(*row_b as i64, *col_b as i64) == Tile::Tree {
                            match AABB::new(*col_a, *col_b, *row_a, *row_b) {
                                None => {}
                                Some(aabb) => {
                                    //println!("Found AABB {:#?}", aabb);
                                    found.insert(aabb);
                                }
                            };
                        }       
                    }
                }
            }
        }

        //println!("Tiles {:#?} gave aabb count {}", self.tiles, found.len());
        //println!("aabb is {:#?}", found);
        found.len()
    }

    pub fn part1(&self) -> usize {
        let mut count = 0;
        for row_nr in 0..self.tiles.len() {
            for col_nr in 0..self.tiles[0].len() {
                if self.tile_at(row_nr as i64, col_nr as i64) == Tile::Tree {
                    // println!("Found single tree X at ({},{})", col_nr, row_nr);
                    let max_d_rows = self.tiles.len() - row_nr;
                    let max_d_cols = self.tiles[0].len() - col_nr;
                    let max_d = if max_d_cols < max_d_rows {
                        max_d_cols
                    } else {
                        max_d_rows
                    };

                    for delta in 1..max_d {
                        if self.tile_at((row_nr+delta) as i64, col_nr as i64) == Tile::Tree &&
                            self.tile_at(row_nr as i64, (col_nr+delta) as i64) == Tile::Tree &&
                            self.tile_at((row_nr+delta) as i64, (col_nr+delta) as i64) == Tile::Tree {
                                println!("Found AABB at {} {} + {}", col_nr, row_nr, delta);
                                count+=1;
                        }
                    }
                }
            }
        }
        count
    }

    pub fn part2(&self) -> usize {
        let mut count = self.part1();

        for row_nr in 0..self.tiles.len() {
            for col_nr in 0..self.tiles[0].len() {
                if self.tile_at(row_nr as i64, col_nr as i64) == Tile::Tree {
                    // println!("Found single tree X at ({},{})", col_nr, row_nr);
                    let max_d_rows = (self.tiles.len() - row_nr) as i64;
                    let max_d_cols = (self.tiles[0].len() - col_nr) as i64;

                    for delta_col in 1..max_d_cols {
                        for delta_row in 1..max_d_rows {
                            let a_row = row_nr as i64;
                            let a_col = col_nr as i64;

                            let b_col = a_col + delta_col;
                            let b_row = a_row + delta_row;

                            let c_col = b_col - delta_row;
                            let c_row = b_row + delta_col;

                            let d_col = c_col - delta_col;
                            let d_row = c_row - delta_row;
                            

                            if self.tile_at(b_row , b_col ) == Tile::Tree &&
                                self.tile_at(c_row, c_col ) == Tile::Tree &&
                                self.tile_at(d_row, d_col ) == Tile::Tree {
                                    println!("Found ROTATED at {} {} + {}/{}", a_col, a_row, delta_row, delta_col);
                                    count+=1;
                            }
                        }
                    }
                }
            }
        }
        count
    }

    
    #[allow(dead_code)]
    pub fn show(&self) {
        for row_nr in 1..self.tiles.len()-1 {
            let mut row = self.tiles[row_nr].clone();
            row.pop();
            row.remove(0);
            
            let formatted: String = row.iter().map( |i| format!("{}", match i {
                Tile::Tree => '@',
                Tile::Empty => '.',
            })).collect();
            println!("show -> {:#?}", formatted);
        }
    }


}


const sample2_1a:&str = "#...#
.....
.....
.....
#...#";

const sample2_1b: &str = ".#...
....#
.....
#....
...#.";

const sample2_1c: &str = "..#..
.....
#...#
.....
..#..
";

const sample2_1d: &str = "....#..
.......
#......
.......
......#
.......
..#....";

#[cfg(test)]
mod tests {
    // Run these tests using:
    // $ cargo test --package adventurs --bin adventurs -- y2025::d4::tests --nocapture

    use super::*;
    use crate::input;

    #[test]
    fn test_p1p2() {
        // Try non-seperate tests.
        // Run as: 
        // cargo test --package adventurs --bin adventurs -- y2025::d4::tests --nocapture
        {
            let day3 = Day3::from_lines(&"#...#
.....
..#.#
.....
#.#.#");
            assert_eq!(day3.candidate_corner_cols().len(), 3); // p1 sample
            assert_eq!(day3.squares(), 2); // p1 sample
            assert_eq!(day3.part1(), 2); // p1 sample

            // -----------------    
            let day3 = Day3::from_lines(&"#.#.#
.....
#.#.#
.....
#.#.#");
            assert_eq!(day3.squares(), 5); // p1 sample    
            assert_eq!(day3.part1(), 5); // p1 sample
            // -----------------

            let day3 = Day3::from_lines(&"#####
#####
#####
#####
#####");
            assert_eq!(day3.squares(), 30); // p1 sample
            assert_eq!(day3.part1(), 30); // p1 sample
        }
        
        {
            let pbuf = input::get_input("2026_d3.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();
            let day3 = Day3::from_lines(&content);
            assert_eq!(day3.part1(), 390); // p1 sample
            // let actual = day3.squares();
            // assert_eq!(actual, 390); // p1 skarp
        }
        {
            let day3 = Day3::from_lines(sample2_1a);
            assert_eq!(day3.part2(), 1); // p2 sample
            let day3 = Day3::from_lines(sample2_1b);
            assert_eq!(day3.part2(), 1); // p2 sample
            let day3 = Day3::from_lines(sample2_1c);
            assert_eq!(day3.part2(), 1); // p2 sample
            let day3 = Day3::from_lines(sample2_1d);
            assert_eq!(day3.part2(), 1); // p2 sample
        }
        
        {
            let pbuf = input::get_input("2026_d3.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();
            let day3 = Day3::from_lines(&content);
            assert_eq!(day3.part2(), 2408); // p2 skarp
        }
        
    }
}
