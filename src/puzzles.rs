use std::{collections::HashMap, fs, path::Path};

use crate::utils::timing::timed_execution;

pub mod p2023_01;
pub mod p2023_02;
pub mod p2023_03;
pub mod p2023_04;
pub mod p2023_05;

pub struct AdventCalendar {
    year: u16,
    puzzles: HashMap<u8, Box<dyn Solveable>>,
}

pub trait SolveableCollection {
    fn solve(&self, puzzle_num: u8) -> i64;
    fn solve_all(&self);
}

pub trait Solveable {
    fn solve(&self) -> i64;
}

impl SolveableCollection for AdventCalendar {
    fn solve(&self, puzzle_num: u8) -> i64 {
        let (answer, milliseconds) = timed_execution(|| {
            self.puzzles
                .get(&puzzle_num)
                .expect(
                    format!("Puzzle {} wasn't found for year {}", puzzle_num, self.year).as_str(),
                )
                .solve()
        });
        println!("{} ({}ms)", answer, milliseconds);
        answer
    }

    fn solve_all(&self) {
        println!(
            "\n({}ms)",
            timed_execution(|| {
                for (puzzle_num, puzzle) in &self.puzzles {
                    let (answer, milliseconds) = timed_execution(|| puzzle.solve());
                    println!("Puzzle [{}]: {} ({}ms)", puzzle_num, answer, milliseconds);
                }
            })
            .1
        )
    }
}

pub fn get_calendars() -> HashMap<u16, AdventCalendar> {
    let mut calendars = HashMap::new();

    let puzzles_2023: Vec<(u8, Box<dyn Solveable>)> = vec![
        (1, Box::new(crate::puzzles::p2023_01::Year2023Puzzle01 {})),
        (2, Box::new(crate::puzzles::p2023_02::Year2023Puzzle02 {})),
        (3, Box::new(crate::puzzles::p2023_03::Year2023Puzzle03 {})),
        (4, Box::new(crate::puzzles::p2023_04::Year2023Puzzle04 {})),
        (5, Box::new(crate::puzzles::p2023_05::Year2023Puzzle05 {})),
    ];

    calendars.insert(
        2023,
        AdventCalendar {
            year: 2023,
            puzzles: puzzles_2023
                .into_iter()
                .collect::<HashMap<_, Box<dyn Solveable>>>(),
        },
    );

    calendars
}

pub fn solve(calendar_year: &u16, puzzle_num: &Option<u8>) -> Option<i64> {
    let calendars = get_calendars();
    let calendar = calendars
        .get(calendar_year)
        .expect(format!("No advent calendar found for year [{}]", calendar_year).as_str());

    let mut answer: Option<i64> = Option::None;
    if puzzle_num.is_some() {
        let actual = calendar.solve(puzzle_num.unwrap());
        answer = Option::Some(actual);
    } else {
        calendar.solve_all();
    }

    answer
}

pub fn init_puzzle(calendar_year: &u16, puzzle_num: &u8) -> String {
    // puzzle directory path
    let puzzle_dir_str = format!("src/puzzles/p{}_{:0>2}", calendar_year, puzzle_num);
    let puzzle_dir_path = Path::new(puzzle_dir_str.as_str());

    // initialize directory if one doesn't exist
    let is_new_puzzle = !puzzle_dir_path.exists();
    if is_new_puzzle {
        fs::create_dir_all(puzzle_dir_path)
            .expect(format!("Unable to create puzzle directory [{}]", puzzle_dir_str).as_str());

        let puzzle_module_file_str = format!("{}/mod.rs", puzzle_dir_str);
        fs::write(
            &puzzle_module_file_str,
            format!(
                "use std::fs::File;
use std::io::{{BufReader, Lines}};

use crate::puzzles::Solveable;
use crate::utils::files::read_lines;

pub struct Year{0}Puzzle{1:0>2} {{}}

impl Solveable for Year{0}Puzzle{1:0>2} {{
    fn solve(&self) -> i64 {{
        let mut result = 0;
        if let Ok(lines) = read_lines(\"src/puzzles/p{0}_{1:0>2}/input.txt\") {{
            result = self.part_1(lines);
        }}

        result
    }}
}}

impl Year2023Puzzle05 {{
    fn part_1(&self, lines: Lines<BufReader<File>>) -> i64 {{
        0
    }}
}}
",
                calendar_year, puzzle_num
            ),
        )
        .expect(
            format!(
                "Unable to create puzzle module file [{}]",
                &puzzle_module_file_str
            )
            .as_str(),
        );

        println!(
            "New puzzle was created: {0}

Make sure to do the following:
1. Add `pub mod p{1}_{2:0>2};` in src/puzzles.rs (adds new puzzle module)
2. Modify get_calendars() in src/puzzles.rs to include the new puzzle
",
            puzzle_dir_str, calendar_year, puzzle_num
        );
    }

    puzzle_dir_str
}

pub fn write_problem_parts(puzzle_dir_str: &str, problem_parts: &Vec<String>) {
    problem_parts.into_iter().enumerate().for_each(|(i, part)| {
        let puzzle_part_str = format!("{}/part_{}.md", puzzle_dir_str, i + 1);
        fs::write(&puzzle_part_str, part)
            .expect(format!("Error writing puzzle part {}", &puzzle_part_str).as_str())
    });
}
pub fn write_input(puzzle_dir_str: &str, input: String) {
    let puzzle_input_str = format!("{}/input.txt", puzzle_dir_str);
    fs::write(&puzzle_input_str, input)
        .expect(format!("Error writing puzzle input {}", &puzzle_input_str).as_str())
}
