use std::{
    fs::File,
    io::{self, BufReader, Read},
    path::PathBuf,
};

use anyhow::{Result, bail};
use clap::Parser;

#[derive(Parser)]
struct Args {
    #[arg(value_parser = clap::value_parser!(u16).range(2015..=2025))]
    year: u16,

    #[arg(value_parser = clap::value_parser!(u8).range(1..=25))]
    day: u8,

    #[arg(value_parser = clap::value_parser!(u8).range(1..=2))]
    part: u8,

    #[arg(short = 'i', long)]
    input_file: Option<PathBuf>,
}

/// Trims newlines from the start and the end of the string.
///
/// Use this to get rid of empty lines at the beginning and the end of multi-line input.
fn trim_newlines(input: &str) -> &str {
    input.trim_start_matches("\n").trim_end_matches("\n")
}

/// Maps the given year-day-part combination to the solution to execute.
fn map_to_solution(year: u16, day: u8, part: u8) -> Option<Box<aoc_common_router::Solution>> {
    aoc_common_router::map_to_solution(year, day, part)
}

/// Reads the entire input as a string from the given file or stdin.
fn read_input_to_string(input_file: Option<PathBuf>, fallback_file: PathBuf) -> Result<String> {
    let mut buffer = String::new();

    let mut reader: Box<dyn Read> = if let Some(input_file) = input_file {
        eprintln!("Reading input from file: {:?}", input_file);
        Box::new(File::open(input_file)?)
    } else if fallback_file.exists() {
        eprintln!("Reading input from file: {:?}", fallback_file);
        Box::new(File::open(fallback_file)?)
    } else {
        eprintln!("Reading input from stdin");
        Box::new(BufReader::new(io::stdin().lock()))
    };
    reader.read_to_string(&mut buffer)?;

    Ok(buffer)
}

fn main() -> Result<()> {
    let args = Args::parse();

    // Retrieve the corresponding solution.
    let Some(solution) = map_to_solution(args.year, args.day, args.part) else {
        bail!(
            "Solution {} not implemented for aoc-{}-{}",
            args.part,
            args.year,
            args.day,
        );
    };

    // Read the input.
    let fallback_file = [
        args.year.to_string(),
        args.day.to_string(),
        String::from("input.txt"),
    ]
    .into_iter()
    .collect::<PathBuf>();
    let input = read_input_to_string(args.input_file, fallback_file)?;
    let input = trim_newlines(&input);

    // Run it and print the result.
    println!("{}", solution(input)?);

    Ok(())
}
