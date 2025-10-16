use clap::{Parser, Subcommand};

pub mod puzzles;
pub mod utils;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// solves puzzles
    Solve {
        /// the calendar year
        calendar_year: u16,

        /// the puzzle number
        #[arg(short, long)]
        puzzle_num: Option<u8>,
    },
    /// initializes puzzles
    Init {
        /// the calendar year
        calendar_year: u16,

        /// the puzzle number
        puzzle_num: u8,
    },
    /// answers a puzzle part
    Answer {
        /// the calendar year
        calendar_year: u16,

        /// the puzzle number
        puzzle_num: u8,

        /// the puzzle part
        puzzle_part: u8,
    },
}

fn main() {
    match &Cli::parse().command {
        Commands::Solve {
            calendar_year,
            puzzle_num,
        } => {
            puzzles::solve(calendar_year, puzzle_num);
        }
        Commands::Init {
            calendar_year,
            puzzle_num,
        } => {
            let aoc_client =
                utils::aoc::create_client().expect("Error creating Advent of Code client");
            let problem_parts =
                utils::aoc::get_problem_parts(&aoc_client, calendar_year, puzzle_num);
            let input = utils::aoc::get_input(&aoc_client, calendar_year, puzzle_num);

            let puzzle_dir_str = puzzles::init_puzzle(calendar_year, puzzle_num);
            puzzles::write_problem_parts(puzzle_dir_str.as_str(), &problem_parts);
            puzzles::write_input(puzzle_dir_str.as_str(), input);
        }
        Commands::Answer {
            calendar_year,
            puzzle_num,
            puzzle_part,
        } => {
            let answer = puzzles::solve(calendar_year, &Some(*puzzle_num)).unwrap();

            let aoc_client =
                utils::aoc::create_client().expect("Error creating Advent of Code client");
            utils::aoc::answer(&aoc_client, calendar_year, puzzle_num, *puzzle_part, answer);
        }
    }
}
