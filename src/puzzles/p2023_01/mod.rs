use crate::puzzles::Solveable;
use crate::utils::files::read_lines;

struct WordedDigit<'a> {
    word: &'a str,
    str: &'a str,
}

const ONE: WordedDigit = WordedDigit {
    word: "one",
    str: "1",
};

const TWO: WordedDigit = WordedDigit {
    word: "two",
    str: "2",
};

const THREE: WordedDigit = WordedDigit {
    word: "three",
    str: "3",
};

const FOUR: WordedDigit = WordedDigit {
    word: "four",
    str: "4",
};

const FIVE: WordedDigit = WordedDigit {
    word: "five",
    str: "5",
};

const SIX: WordedDigit = WordedDigit {
    word: "six",
    str: "6",
};

const SEVEN: WordedDigit = WordedDigit {
    word: "seven",
    str: "7",
};

const EIGHT: WordedDigit = WordedDigit {
    word: "eight",
    str: "8",
};

const NINE: WordedDigit = WordedDigit {
    word: "nine",
    str: "9",
};

fn find_all_digits(line: &str, all_worded_digits: &[WordedDigit; 9]) -> Vec<String> {
    let mut matches: Vec<(usize, String)> = Vec::new();
    for worded_digit in all_worded_digits {
        for i in line
            .match_indices(worded_digit.word)
            .map(|(i, _)| i)
            .collect::<Vec<usize>>()
        {
            matches.push((i, String::from(worded_digit.str)));
        }
    }

    for (byte_index, character) in line.char_indices() {
        if character.is_digit(10) {
            matches.push((byte_index, String::from(character)));
        }
    }

    matches.sort();
    matches.into_iter().map(|(_, s)| s).collect()
}

pub struct Year2023Puzzle01 {}

impl Solveable for Year2023Puzzle01 {
    fn solve(&self) -> i64 {
        let mut calibration_values_sum = 0;
        if let Ok(lines) = read_lines("src/puzzles/p2023_01/input.txt") {
            let all_worded_digits = [ONE, TWO, THREE, FOUR, FIVE, SIX, SEVEN, EIGHT, NINE];
            for line in lines.map_while(Result::ok) {
                let digits = find_all_digits(&line, &all_worded_digits);
                let first_digit = digits.first().expect("No digits were found in {line}");
                let last_digit = digits.last().expect("No digits were found in {line}");
                let calibration_value =
                    format!("{first_digit}{last_digit}").parse::<i64>().unwrap();
                calibration_values_sum += calibration_value;
            }
        }

        calibration_values_sum
    }
}
