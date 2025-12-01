use crate::puzzles::Solveable;
use crate::utils::files::read_lines;

pub struct Year2023Puzzle02 {}

impl Solveable for Year2023Puzzle02 {
    fn solve(&self) -> i64 {
        let mut result: i64 = 0;

        if let Ok(lines) = read_lines("src/puzzles/p2023_02/input.txt") {
            for line in lines.map_while(Result::ok) {
                let line_split = Vec::from_iter(line.split(":"));

                let mut min_red_cubes = 0;
                let mut min_green_cubes = 0;
                let mut min_blue_cubes = 0;
                for revealed in line_split[1].trim().split(";") {
                    for color_revealed in revealed.trim().split(",") {
                        let color_revealed_split = Vec::from_iter(color_revealed.trim().split(" "));
                        let amt = color_revealed_split[0].trim().parse::<i64>().unwrap();

                        match color_revealed_split[1].trim() {
                            "red" => {
                                if amt > min_red_cubes {
                                    min_red_cubes = amt;
                                }
                            }
                            "green" => {
                                if amt > min_green_cubes {
                                    min_green_cubes = amt;
                                }
                            }
                            "blue" => {
                                if amt > min_blue_cubes {
                                    min_blue_cubes = amt;
                                }
                            }
                            &_ => continue,
                        }
                    }
                }

                let power = min_red_cubes * min_green_cubes * min_blue_cubes;
                result += power;
            }
        }

        result
    }
}
