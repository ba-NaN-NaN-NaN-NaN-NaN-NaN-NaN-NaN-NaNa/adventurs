use std::char::{self, ToLowercase};
use std::{collections::HashSet, hash::Hash};
use std::collections::VecDeque;
use crate::{grids::basic2d::{self, Grid2d, GridDirs8}, input};
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    Obstruction,
    Damaged,
    Vertial,
    Horiz,
    CornerTL,
    CornerTR,
    CornerBL,
    CornerBR,
}

impl Tile {
    pub fn from_char(ch: char) -> Tile {
        match ch {
            '#' => Tile::Obstruction,
            '.' => Tile::Damaged,
            '|' => Tile::Vertial,
            '-' => Tile::Horiz,
            'F' => Tile::CornerTL,
            '7' => Tile::CornerTR,
            'L' => Tile::CornerBL,
            'J' => Tile::CornerBR,
            _ => { panic!("jkh ")}
        }
    }

    fn to_char(&self) -> char {
        match self {
            Tile::Obstruction => {'#'},
            Tile::Damaged => {'.'},
            Tile::Vertial => {'|'},
            Tile::Horiz => {'-'},
            Tile::CornerTL => {'F'},
            Tile::CornerTR => {'7'},
            Tile::CornerBL => {'L'},
            Tile::CornerBR => {'J'},
        }
    }


    fn print_time(&self, row:usize, col:usize) -> i64 {
        let position_factor = 1 + row + 1000 * col;
        let base_time = match self {
            Tile::Obstruction => {0},
            Tile::Damaged => {0},
            Tile::Vertial => {2},
            Tile::Horiz => {3},
            Tile::CornerTL => {5},
            Tile::CornerTR => {7},
            Tile::CornerBL => {11},
            Tile::CornerBR => {13},
        };
        let toreturn = (position_factor as i64) * base_time;
        // println!("'{:?}'.print_time(row_nr={}, col_nr={}) -> {}", self, row, col, toreturn);
        toreturn
    }
}


#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct Day9 {
    mainboard: Mainboard,
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct Mainboard {
    tiles: Vec<Vec<Tile>>,
}


impl fmt::Display for Mainboard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_str())
    }
}

impl Mainboard {
    pub fn from_content(content: &str) -> Mainboard {
        let mut tiles: Vec<Vec<Tile>> = Vec::new();

        for line in content.split("\n") {
            let trimmed = line.trim();
            if trimmed.len() == 0 {
                continue;
            }

            tiles.push(Mainboard::single_line(trimmed));
        }
        Mainboard { tiles }
    }

    fn single_line(line: &str) -> Vec<Tile> {
        let mut tiles: Vec<Tile> = Vec::new();
        for ch in line.chars() {
            tiles.push(Tile::from_char(ch));
        }
        tiles
    }

    fn to_str(&self) -> String {
        let mut toreturn_rows : Vec<String> = Vec::new();
        for row in self.tiles.iter() {
            let formatted: String = row.iter().map(|t| t.to_char()).collect();
            toreturn_rows.push(formatted);
        };
        toreturn_rows.join("\n").to_string()
    }

    pub fn part1_len(&self) -> usize {
        for candidate_len in 1..self.tiles.len()+1 {
            // if self.part1_can_fit(candidate_len) {
               //  return candidate_len
            // }
        }
        panic!("part1_len() got NO fit for {:?}", self.tiles);
    }

    pub fn print_time(&self) -> i64 {
        let mut toreturn = 0;
        for row_nr in 0..self.tiles.len() {
            for col_nr in 0..self.tiles[0].len() {
                let tile = self.tiles[row_nr][col_nr];
                toreturn += tile.print_time(row_nr, col_nr);
            }
        }
        toreturn
    }

    pub fn tile_at(&self, row_nr: i64, col_nr: i64) -> Tile {
        if row_nr < 0 || col_nr < 0 {
            return Tile::Obstruction
        }

        if row_nr >= (self.tiles.len() as i64) {
            return Tile::Obstruction
        }

        if col_nr >= (self.tiles[0].len() as i64) {
            return Tile::Obstruction
        }

        self.tiles[row_nr as usize][col_nr as usize]
    }

    pub fn fully_deduce(&self) -> Mainboard {
        self.clone()
    }

    pub fn deduce(&self) -> Mainboard {
        // Deduce where possible.
        let mut toreturn = self.clone();

        for row_nr in 0..self.tiles.len() as i64 {
            for col_nr in 0..self.tiles[0].len() as i64 {
                let tile = self.tile_at(row_nr, col_nr);
                if tile == Tile::Damaged {
                    let above = self.tile_at(row_nr-1, col_nr);
                    let below = self.tile_at(row_nr+1, col_nr);
                    let left = self.tile_at(row_nr, col_nr-1);
                    let right = self.tile_at(row_nr, col_nr+1);

                    // Constrained by two mandatory connection.
                    let must_above = above == Tile::Vertial || above == Tile::CornerTL || above == Tile::CornerTR;
                    let must_below = below == Tile::Vertial || below == Tile::CornerBL || below == Tile::CornerBR;
                    let must_left = left == Tile::Horiz || left == Tile::CornerTL || left == Tile::CornerBL;
                    let must_right = right == Tile::Horiz || right == Tile::CornerTR || right == Tile::CornerBR;

                    if must_above && must_below { toreturn.tiles[row_nr as usize][col_nr as usize] = Tile::Vertial;  }
                    if must_left && must_right { toreturn.tiles[row_nr as usize][col_nr as usize] = Tile::Horiz;  }

                    if must_above && must_left { toreturn.tiles[row_nr as usize][col_nr as usize] = Tile::CornerBR;  }
                    if must_above && must_right { toreturn.tiles[row_nr as usize][col_nr as usize] = Tile::CornerBL; }
                    if must_below && must_left { toreturn.tiles[row_nr as usize][col_nr as usize] = Tile::CornerTR;  }
                    if must_below && must_right { toreturn.tiles[row_nr as usize][col_nr as usize] = Tile::CornerTL;  }

                    let changed = toreturn.tiles[row_nr as usize][col_nr as usize];
                    if changed != tile {
                        // println!("Mandatory connection set row_nr={}, col_nr={} into a {}", row_nr, col_nr, changed.to_char());
                    }

                    // Constrained by two unconnectables.
                    let above_connectable = above == Tile::Damaged || above == Tile::Vertial || above == Tile::CornerTL || above == Tile::CornerTR;
                    let below_connectable = below == Tile::Damaged || below == Tile::Vertial || below == Tile::CornerBL || below == Tile::CornerBR;
                    let left_connectable = left == Tile::Damaged || left == Tile::Horiz || left == Tile::CornerTL || left == Tile::CornerBL;
                    let right_connectable = right == Tile::Damaged || right == Tile::Horiz || right == Tile::CornerTR || right == Tile::CornerBR;

                    match (left_connectable, above_connectable, right_connectable, below_connectable) {
                        (false, false, true, true) => {
                            toreturn.tiles[row_nr as usize][col_nr as usize] = Tile::CornerTL;
                        }
                        (true, true, false, false) => {
                            toreturn.tiles[row_nr as usize][col_nr as usize] = Tile::CornerBR;
                        }
                        (false, true, true,  false) => {
                            toreturn.tiles[row_nr as usize][col_nr as usize] = Tile::CornerBL;
                        }
                        ( true, false, false,true) => {
                            toreturn.tiles[row_nr as usize][col_nr as usize] = Tile::CornerTR;
                        }

                        ( true, false,true, false) => {
                            toreturn.tiles[row_nr as usize][col_nr as usize] = Tile::Horiz;
                        }
                        ( false,true, false,true) => {
                            toreturn.tiles[row_nr as usize][col_nr as usize] = Tile::Vertial;
                        }

                        (_,_,_,_) => {}
                    };

                    let changed = toreturn.tiles[row_nr as usize][col_nr as usize];
                    if changed != tile {
                        // println!("Connectability constraint set row_nr={}, col_nr={} into a {}", row_nr, col_nr, changed.to_char());
                    }

                }
            }
        }
        if self.tiles == toreturn.tiles {
            // No change.
            return toreturn
        } else {
            // this iteration changed something, do another round:
            return toreturn.deduce()
        }
    }
/*
    pub fn part1_can_fit(&self, candidate_len: usize) -> bool {
        let mut instructions: Vec<Tile> = Vec::new();
        instructions.resize_with(candidate_len, || {Tile::Any});

        for i in 0..self.colors.len() {
            let color_to_fit = self.colors[i];
            if color_to_fit == Tile::Any {
                continue;
            }
            let pos_to_fit = i % candidate_len;
            if instructions[pos_to_fit] == color_to_fit || instructions[pos_to_fit] == Tile::Any {
                instructions[pos_to_fit] = color_to_fit;
            } else {
                return false
            }
        }
        let instr: String = instructions.iter().map(|c|c.to_char()).collect();
        println!("Success to fit {} into instructions {:#?} of len {}", self.to_str(), instr, candidate_len);
        true
    }
    */
    
}
 

impl Day9 {
    pub fn from_lines(content: &str) -> Day9 {
        let mut mainboard = Mainboard::from_content(content);

        Day9 {
            mainboard,
        }
    }

    pub fn part1(&self) -> i64 {
        let deduced = self.mainboard.deduce();
        deduced.print_time()
    }

    pub fn part2(&self) -> i64 {
        let deduced = self.mainboard.fully_deduce();
        deduced.print_time()
    }
    
    #[allow(dead_code)]
    pub fn show(&self) {
         /*
        for pattern in self.mainboard.iter() {
            println!(" > {}", pattern);
        }
         */
        panic!("fdkj")
    }


}




#[cfg(test)]
mod tests {
    // Run these tests using:
    // $ cargo test --package adventurs --bin adventurs -- y2025::d4::tests --nocapture

    

    use super::*;
    use crate::input;

    
    #[test]
    fn test_print_times() {
        assert_eq!(13, Tile::from_char('J').print_time(0, 0));
        let tiny_mainboard = "F-7
|#|
L-J";
        let board = Mainboard::from_content(&tiny_mainboard);
        assert_eq!(50104, board.print_time());
    }


        
    #[test]
    fn test_deduce() {

        // A few super simles.
        {
            let simple_in = "F.7\n\
                                     ...\n\
                                     L.J".replace(" ","");
            let simple_out = "F-7\n\
                                      |.|\n\
                                      L-J".replace(" ","");
            let mainboard_in = Mainboard::from_content(&simple_in);
            let mainboard_out = Mainboard::from_content(&simple_out);
            assert_eq!(mainboard_in.to_str(), simple_in);
            assert_eq!(mainboard_out.to_str(), simple_out);
            let deduced = mainboard_in.deduce();
            println!("Deduced simple mainboard \n\n{}\n", deduced.to_str());
            assert_eq!(deduced.to_str(), mainboard_out.to_str());
        }


        let incomplete = "...#..
......
F...F.
L..7..
......
...#..";
        let mainboard = Mainboard::from_content(&incomplete);

        // Round-trip sanity check
        assert_eq!(mainboard.to_str(), incomplete);

        let deduced = mainboard.deduce();
        println!("Deduced mainboard \n\n{}\n", deduced.to_str());
        assert_eq!(deduced.to_str(), "F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ");
    }

#[test]
    fn test_fully_deduce() {
        {
            let point_left_off = "F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";
            let fully_looped = "F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ";
            assert_eq!(fully_looped, Mainboard::from_content(point_left_off).fully_deduce().to_str());
        }
    }

    

    #[test]
    fn test_p1p2() {
        // Try non-seperate tests.
        // Run as: 
        // cargo test --package adventurs --bin adventurs -- y2025::d4::tests --nocapture
        {
            let pbuf = input::get_input("2026_d9_sample.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();

            let day9 = Day9::from_lines(&content);
            // println!("Got day9 {:#?}", day9);
            assert_eq!(day9.part1(), 1853455); // p1 sample
        }
        {
            let pbuf = input::get_input("2026_d9.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();

            let day9 = Day9::from_lines(&content);
            assert_eq!(day9.part1(), 7966856582); // p1 skarp
        }

        {
            let sample = "...#..
......
F...F.
L..7..
......
...#..";
            let day9 = Day9::from_lines(&sample);
            assert_eq!(day9.part1(), 290521); // Inline sample
            assert_eq!(day9.part2(), 662985); // Inline sample
        }

        {
            let pbuf = input::get_input("2026_d9_sample.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();
            let single_line_content: String = content.replace("\n", "");
            let day9 = Day9::from_lines(&single_line_content);
            // println!("Got day9 {:#?}", day9);
            assert_eq!(day9.part2(), 2663193); // p1 sample
        }
        {
            let pbuf = input::get_input("2026_d9.txt").unwrap();
            let content = input::readstring(&pbuf).unwrap();
            let single_line_content: String = content.replace("\n", "");
            let day9 = Day9::from_lines(&single_line_content);
            assert_eq!(day9.part2(), 0); // p1 skarp
        }
    }
}
