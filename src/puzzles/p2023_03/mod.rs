use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::hash::Hash;
use std::io::{BufReader, Lines};

use crate::puzzles::Solveable;
use crate::utils::files::read_lines;

pub struct Year2023Puzzle03 {}

impl Solveable for Year2023Puzzle03 {
    fn solve(&self) -> i32 {
        let mut result = 0;
        if let Ok(lines) = read_lines("src/puzzles/p2023_03/input.txt") {
            let (possible_parts_by_point, symbols) = self.read_grid(lines);
            // result = self.part_1(possible_parts_by_point, symbols);
            result = self.part_2(possible_parts_by_point, symbols);
        }

        result
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Point {
    row: usize,
    col: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct EnginePart {
    starting_point: Point,
    length: usize,
    number: i32,
}

impl Ord for EnginePart {
    fn cmp(&self, other: &Self) -> Ordering {
        let row_cmp = self.starting_point.row.cmp(&other.starting_point.row);
        match row_cmp {
            Ordering::Equal => self.starting_point.col.cmp(&other.starting_point.col),
            _ => row_cmp,
        }
    }
}

impl PartialOrd for EnginePart {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

struct EnginePartBuilder {
    starting_point: Point,
    working_str: String,
}

impl EnginePartBuilder {
    pub fn from(starting_point: Point, starting_char: char) -> EnginePartBuilder {
        EnginePartBuilder {
            starting_point,
            working_str: String::from(starting_char),
        }
    }

    fn append(&self, c: char) -> EnginePartBuilder {
        EnginePartBuilder {
            starting_point: self.starting_point,
            working_str: String::from(format!("{}{}", self.working_str, c)),
        }
    }

    fn build(&self) -> EnginePart {
        EnginePart {
            starting_point: self.starting_point,
            length: self.working_str.len(),
            number: self
                .working_str
                .parse()
                .expect(format!("Unable to parse {} into i32", self.working_str).as_str()),
        }
    }
}

impl Year2023Puzzle03 {
    fn read_grid(
        &self,
        lines: Lines<BufReader<File>>,
    ) -> (HashMap<Point, EnginePart>, Vec<(Point, char)>) {
        let mut possible_parts_by_row: Vec<Vec<EnginePart>> = Vec::new();
        let mut symbols: Vec<(Point, char)> = Vec::new();
        for (row, line) in lines.map_while(Result::ok).into_iter().enumerate() {
            let mut possible_parts: Vec<EnginePart> = Vec::new();
            let mut possible_part_bldr: Option<EnginePartBuilder> = None;

            for (col, c) in line.char_indices() {
                let point = Point { row, col };
                if c.is_ascii_digit() {
                    possible_part_bldr = possible_part_bldr.map_or_else(
                        || Some(EnginePartBuilder::from(point, c)),
                        |b| Some(b.append(c)),
                    );
                } else {
                    if possible_part_bldr.is_some() {
                        possible_parts.push(possible_part_bldr.unwrap().build());
                        possible_part_bldr = None;
                    }

                    if c != '.' {
                        symbols.push((point, c));
                    }
                }
            }

            if possible_part_bldr.is_some() {
                possible_parts.push(possible_part_bldr.unwrap().build());
            }
            possible_parts_by_row.push(possible_parts);
        }

        let mut possible_parts_by_point: HashMap<Point, EnginePart> = HashMap::new();
        for (r, row_parts) in possible_parts_by_row.iter().enumerate() {
            for part in row_parts {
                for part_col in part.starting_point.col..part.starting_point.col + part.length {
                    possible_parts_by_point.insert(
                        Point {
                            row: r,
                            col: part_col,
                        },
                        *part,
                    );
                }
            }
        }

        (possible_parts_by_point, symbols)
    }

    fn find_parts(
        &self,
        possible_parts_by_point: HashMap<Point, EnginePart>,
        symbols: Vec<(Point, char)>,
    ) -> HashSet<EnginePart> {
        let mut parts: HashSet<EnginePart> = HashSet::new();
        for symbol_point in symbols.iter().map(|s| s.0) {
            for row in symbol_point.row - 1..=symbol_point.row + 1 {
                for col in symbol_point.col - 1..=symbol_point.col + 1 {
                    possible_parts_by_point
                        .get(&Point { row, col })
                        .and_then(|part| Some(parts.insert(*part)));
                }
            }
        }

        parts
    }

    fn find_gear_ratios(
        &self,
        possible_parts_by_point: HashMap<Point, EnginePart>,
        symbols: Vec<(Point, char)>,
    ) -> Vec<i32> {
        let mut gear_ratios: Vec<i32> = Vec::new();
        for (symbol_point, symbol) in symbols {
            if symbol != '*' {
                continue;
            }

            let mut symbol_parts: HashSet<EnginePart> = HashSet::new();
            for row in symbol_point.row - 1..=symbol_point.row + 1 {
                for col in symbol_point.col - 1..=symbol_point.col + 1 {
                    possible_parts_by_point
                        .get(&Point { row, col })
                        .and_then(|part| Some(symbol_parts.insert(*part)));
                }
            }

            if symbol_parts.len() == 2 {
                gear_ratios.push(
                    symbol_parts
                        .iter()
                        .map(|p| p.number)
                        .reduce(|acc, pn| acc * pn)
                        .unwrap(),
                );
            }
        }

        gear_ratios
    }

    fn part_1(
        &self,
        possible_parts_by_point: HashMap<Point, EnginePart>,
        symbols: Vec<(Point, char)>,
    ) -> i32 {
        self.find_parts(possible_parts_by_point, symbols)
            .iter()
            .map(|part| part.number)
            .sum()
    }

    fn part_2(
        &self,
        possible_parts_by_point: HashMap<Point, EnginePart>,
        symbols: Vec<(Point, char)>,
    ) -> i32 {
        self.find_gear_ratios(possible_parts_by_point, symbols)
            .into_iter()
            .sum()
    }
}
