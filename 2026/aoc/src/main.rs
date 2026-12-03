use clap::{ArgAction, Parser, Subcommand};
use std::println;

mod day1;
mod day2;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Subcommand)]
enum Solution {
    Day1 {
        #[arg(short, long, value_parser, required = true, num_args = 1.., value_delimiter = ' ')]
        input: Vec<i32>,

        #[clap(long, action=ArgAction::SetFalse)]
        least: bool,
    },
    Day2 {
        #[arg(short, long)]
        input: String,
    },
}

/// Simple program to greet a person
#[derive(Parser, Debug)]
#[command(
    version,
    about = "Advent of code solutions",
    long_about = None,
    subcommand_value_name = "solution/command",
    subcommand_help_heading = "Solutions & Commands"
)]
struct Args {
    #[command(subcommand)]
    solution: Solution,
}

fn main() {
    let args = Args::parse();

    match args.solution {
        Solution::Day1 { input, least } => println!("{}", day1::solve(&input, 3, least)),
        Solution::Day2 { input } => println!("{}", day2::solve(&input)),
    }
}
