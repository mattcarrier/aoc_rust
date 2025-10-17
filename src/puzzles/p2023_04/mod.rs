use std::collections::{HashSet, VecDeque};
use std::fs::File;
use std::io::{BufReader, Lines};

use crate::puzzles::Solveable;
use crate::utils::files::read_lines;

pub struct Year2023Puzzle04 {}

impl Solveable for Year2023Puzzle04 {
    fn solve(&self) -> i32 {
        let mut result = 0;
        if let Ok(lines) = read_lines("src/puzzles/p2023_04/input.txt") {
            // result = self.part_1(lines);
            result = self.part_2(lines);
        }

        result
    }
}

impl Year2023Puzzle04 {
    fn part_2(&self, lines: Lines<BufReader<File>>) -> i32 {
        let mut total_scratchcards = 0;
        let mut queue = VecDeque::new();

        for line in lines.map_while(Result::ok) {
            let mut number_matches = 0;
            let (winning_nums, cards_nums) = self.parse_line(&line);
            for winning_num in winning_nums {
                if cards_nums.contains(&winning_num) {
                    number_matches += 1;
                }
            }

            let copies_won = *queue.pop_front().map(|c| c + 1).get_or_insert(1);
            total_scratchcards += copies_won;
            if number_matches > 0 {
                let mut stack = Vec::new();
                for _ in 0..number_matches {
                    stack.push(queue.pop_front());
                }

                while !stack.is_empty() {
                    let top = stack.pop();
                    if top.is_some() && top.unwrap().is_some() {
                        queue.push_front(top.unwrap().unwrap() + copies_won);
                    } else {
                        queue.push_front(copies_won);
                    }
                }
            }
        }

        total_scratchcards
    }

    fn part_1(&self, lines: Lines<BufReader<File>>) -> i32 {
        let mut total_points = 0;

        for line in lines.map_while(Result::ok) {
            let mut number_matches = 0;
            let mut card_points: i32 = 0;
            let (winning_nums, cards_nums) = self.parse_line(&line);
            for winning_num in winning_nums {
                if cards_nums.contains(&winning_num) {
                    card_points = i32::from(2).pow(number_matches);
                    number_matches += 1;
                }
            }

            total_points += card_points;
        }

        total_points
    }

    fn parse_line(&self, line: &String) -> (Vec<i32>, HashSet<i32>) {
        let card_removed = line.trim().split(":").last().unwrap().trim();
        let mut split_lists = card_removed.split("|");
        let winning_nums_str = split_lists.next().unwrap().trim();
        let card_nums_str = split_lists.last().unwrap().trim();
        (
            Vec::from_iter(
                winning_nums_str
                    .split_whitespace()
                    .map(|s| s.parse().unwrap())
                    .collect::<Vec<i32>>(),
            ),
            HashSet::from_iter(
                card_nums_str
                    .split_whitespace()
                    .map(|s| s.parse().unwrap())
                    .collect::<HashSet<i32>>(),
            ),
        )
    }
}
