use std::{
    fs::File,
    io::{self, BufRead, BufReader, IsTerminal},
    path::PathBuf,
};

use clap::{Parser, ValueEnum};

mod day1;

#[derive(Clone, Debug, ValueEnum)]
enum Solver {
    Day1Part1,
    Day1Part2,
    Day2Part1,
    Day2Part2,
    Day3Part1,
    Day3Part2,
    Day4Part1,
    Day4Part2,
    Day5Part1,
    Day5Part2,
    Day6Part1,
    Day6Part2,
    Day7Part1,
    Day7Part2,
    Day8Part1,
    Day8Part2,
    Day9Part1,
    Day9Part2,
    Day10Part1,
    Day10Part2,
    Day11Part1,
    Day11Part2,
    Day12Part1,
    Day12Part2,
    Day13Part1,
    Day13Part2,
    Day14Part1,
    Day14Part2,
    Day15Part1,
    Day15Part2,
    Day16Part1,
    Day16Part2,
    Day17Part1,
    Day17Part2,
    Day18Part1,
    Day18Part2,
    Day19Part1,
    Day19Part2,
    Day20Part1,
    Day20Part2,
    Day21Part1,
    Day21Part2,
    Day22Part1,
    Day22Part2,
    Day23Part1,
    Day23Part2,
    Day24Part1,
    Day24Part2,
    Day25Part1,
    Day25Part2,
}

/// Advent of code solver
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Input filename
    #[arg(default_value = "-")]
    input: PathBuf,

    /// Which solver to use
    #[arg(short)]
    solver: Solver,
}

fn main() {
    let args = Args::parse();

    let reader: Box<dyn BufRead> = match args.input.to_str() {
        Some("-") => {
            if io::stdin().is_terminal() {
                panic!("No input file provided and nothing piped to stdin.");
            }
            Box::new(BufReader::new(io::stdin().lock()))
        }
        _ => {
            let file = File::open(&args.input).unwrap_or_else(|err| {
                panic!("Could not open {}: {}", args.input.display(), err);
            });
            Box::new(BufReader::new(file))
        }
    };

    match args.solver {
        Solver::Day1Part1 => day1::solve_part1(reader),
        Solver::Day1Part2 => day1::solve_part2(reader),
        _ => panic!("unimplemented"),
    }
}
