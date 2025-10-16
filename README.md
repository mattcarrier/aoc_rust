# aoc_rust

[Advent of Code](https://adventofcode.com) framework and solutions built in rust.

## Setup

This project utilizes [mise](https://mise.jdx.dev/) for installation of all development tools. Install mise and then run `mise install`.

## Layout

* `src/puzzles` contain all solved or working puzzles.
* `src/utils` contain utilities for the frameworks and solutions.

## Usage

* `cargo run init` will create the structure and download the puzzles and input for a specific puzzle year and day
* `cargo run solve` will solve puzzles and show the answers in the console (can solve all puzzles for a given year or a specific puzzle for a year)
* `cargo run answer` will post the answer for a puzzle part back to Advent of Code

All commands provide usage and help instructions for more information.
