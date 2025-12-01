use std::fs::File;
use std::i64;
use std::io::{BufReader, Lines};

use crate::puzzles::Solveable;
use crate::utils::files::read_lines;

pub struct Year2023Puzzle05 {}

impl Solveable for Year2023Puzzle05 {
    fn solve(&self) -> i64 {
        let mut result = 0;
        if let Ok(lines) = read_lines("src/puzzles/p2023_05/input.txt") {
            // result = self.part_1(lines);
            result = self.part_2(lines);
        }

        result
    }
}

impl Year2023Puzzle05 {
    fn part_1(&self, mut lines: Lines<BufReader<File>>) -> i64 {
        let mut seeds: Vec<i64> = Vec::new();
        for seed in lines
            .next()
            .unwrap()
            .unwrap()
            .split_off(7)
            .trim()
            .split_whitespace()
        {
            seeds.push(seed.parse::<i64>().unwrap());
        }

        self.find_min_location(seeds, self.parse_maps(lines))
    }

    fn part_2(&self, mut lines: Lines<BufReader<File>>) -> i64 {
        let mut seeds: Vec<i64> = Vec::new();
        let mut current_seed_range: Option<i64> = None;
        for seed in lines
            .next()
            .unwrap()
            .unwrap()
            .split_off(7)
            .trim()
            .split_whitespace()
        {
            current_seed_range = current_seed_range.map_or_else(
                || Some(seed.parse::<i64>().unwrap()),
                |start| {
                    for i in start..(start + seed.parse::<i64>().unwrap()) {
                        seeds.push(i);
                        print!("{}, ", i);
                    }

                    println!("");

                    None
                },
            );
        }

        self.find_min_location(seeds, self.parse_maps(lines))
    }

    fn find_min_location(&self, seeds: Vec<i64>, lookup_maps: Vec<Vec<(i64, i64, i64)>>) -> i64 {
        seeds
            .iter()
            .map(|seed| {
                let mut res = *seed;
                for ranges in lookup_maps.clone() {
                    for (src, dest, length) in ranges {
                        if res >= src && res < src + length {
                            res = dest + (res - src);
                            break;
                        }
                    }
                }

                res
            })
            .min()
            .unwrap()
            .to_owned()
    }

    fn parse_maps(&self, mut lines: Lines<BufReader<File>>) -> Vec<Vec<(i64, i64, i64)>> {
        let mut lookup_maps: Vec<Vec<(i64, i64, i64)>> = Vec::new();

        let mut map_lines: Vec<String> = Vec::new();
        lines.next();
        for line in lines.map_while(Result::ok) {
            let bytes = line.as_bytes();
            if bytes.is_empty() {
                let maps: Vec<(i64, i64, i64)> = Vec::new();
                lookup_maps.push(self.create_maps(map_lines, maps));
                map_lines = Vec::new();
            } else if bytes[0].is_ascii_digit() {
                map_lines.push(line);
            }
        }

        let maps: Vec<(i64, i64, i64)> = Vec::new();
        lookup_maps.push(self.create_maps(map_lines, maps));
        lookup_maps
    }

    fn create_maps(
        &self,
        lines: Vec<String>,
        mut maps: Vec<(i64, i64, i64)>,
    ) -> Vec<(i64, i64, i64)> {
        for line in lines {
            let num_arr: Vec<&str> = Vec::from_iter(line.split_ascii_whitespace());
            maps.push((
                num_arr[1].parse::<i64>().unwrap(),
                num_arr[0].parse::<i64>().unwrap(),
                num_arr[2].parse::<i64>().unwrap(),
            ));
        }

        maps
    }
}
