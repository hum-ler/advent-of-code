use std::{
    fmt::Display,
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

/// The function to call to execute the solution.
type Solution = dyn Fn(&str) -> Result<Box<dyn Display>>;

/// Maps the given year-day-part combination to the [Solution] to execute.
fn map_to_solution(year: u16, day: u8, part: u8) -> Option<Box<Solution>> {
    match (year, day, part) {
        (2015, 1, 1) => Some(Box::new(aoc_2015_1::part_1)),
        (2015, 1, 2) => Some(Box::new(aoc_2015_1::part_2)),
        (2015, 2, 1) => Some(Box::new(aoc_2015_2::part_1)),
        (2015, 2, 2) => Some(Box::new(aoc_2015_2::part_2)),
        (2015, 3, 1) => Some(Box::new(aoc_2015_3::part_1)),
        (2015, 3, 2) => Some(Box::new(aoc_2015_3::part_2)),
        (2015, 4, 1) => Some(Box::new(aoc_2015_4::part_1)),
        (2015, 4, 2) => Some(Box::new(aoc_2015_4::part_2)),
        (2015, 5, 1) => Some(Box::new(aoc_2015_5::part_1)),
        (2015, 5, 2) => Some(Box::new(aoc_2015_5::part_2)),
        (2015, 6, 1) => Some(Box::new(aoc_2015_6::part_1)),
        (2015, 6, 2) => Some(Box::new(aoc_2015_6::part_2)),
        (2015, 7, 1) => Some(Box::new(aoc_2015_7::part_1)),
        (2015, 7, 2) => Some(Box::new(aoc_2015_7::part_2)),
        (2015, 8, 1) => Some(Box::new(aoc_2015_8::part_1)),
        (2015, 8, 2) => Some(Box::new(aoc_2015_8::part_2)),
        (2015, 9, 1) => Some(Box::new(aoc_2015_9::part_1)),
        (2015, 9, 2) => Some(Box::new(aoc_2015_9::part_2)),
        (2015, 10, 1) => Some(Box::new(aoc_2015_10::part_1)),
        (2015, 10, 2) => Some(Box::new(aoc_2015_10::part_2)),
        (2015, 11, 1) => Some(Box::new(aoc_2015_11::part_1)),
        (2015, 11, 2) => Some(Box::new(aoc_2015_11::part_2)),
        (2015, 12, 1) => Some(Box::new(aoc_2015_12::part_1)),
        (2015, 12, 2) => Some(Box::new(aoc_2015_12::part_2)),
        (2015, 13, 1) => Some(Box::new(aoc_2015_13::part_1)),
        (2015, 13, 2) => Some(Box::new(aoc_2015_13::part_2)),
        (2015, 14, 1) => Some(Box::new(aoc_2015_14::part_1)),
        (2015, 14, 2) => Some(Box::new(aoc_2015_14::part_2)),
        (2015, 15, 1) => Some(Box::new(aoc_2015_15::part_1)),
        (2015, 15, 2) => Some(Box::new(aoc_2015_15::part_2)),
        (2015, 16, 1) => Some(Box::new(aoc_2015_16::part_1)),
        (2015, 16, 2) => Some(Box::new(aoc_2015_16::part_2)),
        (2015, 17, 1) => Some(Box::new(aoc_2015_17::part_1)),
        (2015, 17, 2) => Some(Box::new(aoc_2015_17::part_2)),
        (2015, 18, 1) => Some(Box::new(aoc_2015_18::part_1)),
        (2015, 18, 2) => Some(Box::new(aoc_2015_18::part_2)),
        (2015, 19, 1) => Some(Box::new(aoc_2015_19::part_1)),
        (2015, 19, 2) => Some(Box::new(aoc_2015_19::part_2)),
        (2015, 20, 1) => Some(Box::new(aoc_2015_20::part_1)),
        (2015, 20, 2) => Some(Box::new(aoc_2015_20::part_2)),
        (2015, 21, 1) => Some(Box::new(aoc_2015_21::part_1)),
        (2015, 21, 2) => Some(Box::new(aoc_2015_21::part_2)),
        (2015, 22, 1) => Some(Box::new(aoc_2015_22::part_1)),
        (2015, 22, 2) => Some(Box::new(aoc_2015_22::part_2)),
        (2015, 23, 1) => Some(Box::new(aoc_2015_23::part_1)),
        (2015, 23, 2) => Some(Box::new(aoc_2015_23::part_2)),
        (2015, 24, 1) => Some(Box::new(aoc_2015_24::part_1)),
        (2015, 24, 2) => Some(Box::new(aoc_2015_24::part_2)),
        (2015, 25, 1) => Some(Box::new(aoc_2015_25::part_1)),
        (2016, 1, 1) => Some(Box::new(aoc_2016_1::part_1)),
        (2016, 1, 2) => Some(Box::new(aoc_2016_1::part_2)),
        (2016, 2, 1) => Some(Box::new(aoc_2016_2::part_1)),
        (2016, 2, 2) => Some(Box::new(aoc_2016_2::part_2)),
        (2016, 3, 1) => Some(Box::new(aoc_2016_3::part_1)),
        (2016, 3, 2) => Some(Box::new(aoc_2016_3::part_2)),
        (2016, 4, 1) => Some(Box::new(aoc_2016_4::part_1)),
        (2016, 4, 2) => Some(Box::new(aoc_2016_4::part_2)),
        (2016, 5, 1) => Some(Box::new(aoc_2016_5::part_1)),
        (2016, 5, 2) => Some(Box::new(aoc_2016_5::part_2)),
        (2016, 6, 1) => Some(Box::new(aoc_2016_6::part_1)),
        (2016, 6, 2) => Some(Box::new(aoc_2016_6::part_2)),
        (2016, 7, 1) => Some(Box::new(aoc_2016_7::part_1)),
        (2016, 7, 2) => Some(Box::new(aoc_2016_7::part_2)),
        (2016, 8, 1) => Some(Box::new(aoc_2016_8::part_1)),
        (2016, 8, 2) => Some(Box::new(aoc_2016_8::part_2)),
        (2016, 9, 1) => Some(Box::new(aoc_2016_9::part_1)),
        (2016, 9, 2) => Some(Box::new(aoc_2016_9::part_2)),
        (2016, 10, 1) => Some(Box::new(aoc_2016_10::part_1)),
        (2016, 10, 2) => Some(Box::new(aoc_2016_10::part_2)),
        (2016, 11, 1) => Some(Box::new(aoc_2016_11::part_1)),
        (2016, 11, 2) => Some(Box::new(aoc_2016_11::part_2)),
        (2016, 12, 1) => Some(Box::new(aoc_2016_12::part_1)),
        (2016, 12, 2) => Some(Box::new(aoc_2016_12::part_2)),
        (2016, 13, 1) => Some(Box::new(aoc_2016_13::part_1)),
        (2016, 13, 2) => Some(Box::new(aoc_2016_13::part_2)),
        (2016, 14, 1) => Some(Box::new(aoc_2016_14::part_1)),
        (2016, 14, 2) => Some(Box::new(aoc_2016_14::part_2)),
        (2016, 15, 1) => Some(Box::new(aoc_2016_15::part_1)),
        (2016, 15, 2) => Some(Box::new(aoc_2016_15::part_2)),
        (2016, 16, 1) => Some(Box::new(aoc_2016_16::part_1)),
        (2016, 16, 2) => Some(Box::new(aoc_2016_16::part_2)),
        (2016, 17, 1) => Some(Box::new(aoc_2016_17::part_1)),
        (2016, 17, 2) => Some(Box::new(aoc_2016_17::part_2)),
        (2016, 18, 1) => Some(Box::new(aoc_2016_18::part_1)),
        (2016, 18, 2) => Some(Box::new(aoc_2016_18::part_2)),
        (2016, 19, 1) => Some(Box::new(aoc_2016_19::part_1)),
        (2016, 19, 2) => Some(Box::new(aoc_2016_19::part_2)),
        (2016, 20, 1) => Some(Box::new(aoc_2016_20::part_1)),
        (2016, 20, 2) => Some(Box::new(aoc_2016_20::part_2)),
        (2016, 21, 1) => Some(Box::new(aoc_2016_21::part_1)),
        (2016, 21, 2) => Some(Box::new(aoc_2016_21::part_2)),
        (2016, 22, 1) => Some(Box::new(aoc_2016_22::part_1)),
        (2016, 22, 2) => Some(Box::new(aoc_2016_22::part_2)),
        (2016, 23, 1) => Some(Box::new(aoc_2016_23::part_1)),
        (2016, 23, 2) => Some(Box::new(aoc_2016_23::part_2)),
        (2016, 24, 1) => Some(Box::new(aoc_2016_24::part_1)),
        (2016, 24, 2) => Some(Box::new(aoc_2016_24::part_2)),
        (2016, 25, 1) => Some(Box::new(aoc_2016_25::part_1)),
        (2017, 1, 1) => Some(Box::new(aoc_2017_1::part_1)),
        (2017, 1, 2) => Some(Box::new(aoc_2017_1::part_2)),
        (2017, 2, 1) => Some(Box::new(aoc_2017_2::part_1)),
        (2017, 2, 2) => Some(Box::new(aoc_2017_2::part_2)),
        (2017, 3, 1) => Some(Box::new(aoc_2017_3::part_1)),
        (2017, 3, 2) => Some(Box::new(aoc_2017_3::part_2)),
        (2017, 4, 1) => Some(Box::new(aoc_2017_4::part_1)),
        (2017, 4, 2) => Some(Box::new(aoc_2017_4::part_2)),
        (2017, 5, 1) => Some(Box::new(aoc_2017_5::part_1)),
        (2017, 5, 2) => Some(Box::new(aoc_2017_5::part_2)),
        (2017, 6, 1) => Some(Box::new(aoc_2017_6::part_1)),
        (2017, 6, 2) => Some(Box::new(aoc_2017_6::part_2)),
        (2017, 7, 1) => Some(Box::new(aoc_2017_7::part_1)),
        (2017, 7, 2) => Some(Box::new(aoc_2017_7::part_2)),
        (2017, 8, 1) => Some(Box::new(aoc_2017_8::part_1)),
        (2017, 8, 2) => Some(Box::new(aoc_2017_8::part_2)),
        (2017, 9, 1) => Some(Box::new(aoc_2017_9::part_1)),
        (2017, 9, 2) => Some(Box::new(aoc_2017_9::part_2)),
        (2017, 10, 1) => Some(Box::new(aoc_2017_10::part_1)),
        (2017, 10, 2) => Some(Box::new(aoc_2017_10::part_2)),
        (2017, 11, 1) => Some(Box::new(aoc_2017_11::part_1)),
        (2017, 11, 2) => Some(Box::new(aoc_2017_11::part_2)),
        (2017, 12, 1) => Some(Box::new(aoc_2017_12::part_1)),
        (2017, 12, 2) => Some(Box::new(aoc_2017_12::part_2)),
        (2017, 13, 1) => Some(Box::new(aoc_2017_13::part_1)),
        (2017, 13, 2) => Some(Box::new(aoc_2017_13::part_2)),
        (2017, 14, 1) => Some(Box::new(aoc_2017_14::part_1)),
        (2017, 14, 2) => Some(Box::new(aoc_2017_14::part_2)),
        (2017, 15, 1) => Some(Box::new(aoc_2017_15::part_1)),
        (2017, 15, 2) => Some(Box::new(aoc_2017_15::part_2)),
        (2017, 16, 1) => Some(Box::new(aoc_2017_16::part_1)),
        (2017, 16, 2) => Some(Box::new(aoc_2017_16::part_2)),
        (2017, 17, 1) => Some(Box::new(aoc_2017_17::part_1)),
        (2017, 17, 2) => Some(Box::new(aoc_2017_17::part_2)),
        (2017, 18, 1) => Some(Box::new(aoc_2017_18::part_1)),
        (2017, 18, 2) => Some(Box::new(aoc_2017_18::part_2)),
        (2017, 19, 1) => Some(Box::new(aoc_2017_19::part_1)),
        (2017, 19, 2) => Some(Box::new(aoc_2017_19::part_2)),
        (2017, 20, 1) => Some(Box::new(aoc_2017_20::part_1)),
        (2017, 20, 2) => Some(Box::new(aoc_2017_20::part_2)),
        (2017, 21, 1) => Some(Box::new(aoc_2017_21::part_1)),
        (2017, 21, 2) => Some(Box::new(aoc_2017_21::part_2)),
        (2017, 22, 1) => Some(Box::new(aoc_2017_22::part_1)),
        (2017, 22, 2) => Some(Box::new(aoc_2017_22::part_2)),
        (2017, 23, 1) => Some(Box::new(aoc_2017_23::part_1)),
        (2017, 23, 2) => Some(Box::new(aoc_2017_23::part_2)),
        (2017, 24, 1) => Some(Box::new(aoc_2017_24::part_1)),
        (2017, 24, 2) => Some(Box::new(aoc_2017_24::part_2)),
        (2017, 25, 1) => Some(Box::new(aoc_2017_25::part_1)),
        (2018, 1, 1) => Some(Box::new(aoc_2018_1::part_1)),
        (2018, 1, 2) => Some(Box::new(aoc_2018_1::part_2)),
        (2018, 2, 1) => Some(Box::new(aoc_2018_2::part_1)),
        (2018, 2, 2) => Some(Box::new(aoc_2018_2::part_2)),
        (2018, 3, 1) => Some(Box::new(aoc_2018_3::part_1)),
        (2018, 3, 2) => Some(Box::new(aoc_2018_3::part_2)),
        (2018, 4, 1) => Some(Box::new(aoc_2018_4::part_1)),
        (2018, 4, 2) => Some(Box::new(aoc_2018_4::part_2)),
        (2018, 5, 1) => Some(Box::new(aoc_2018_5::part_1)),
        (2018, 5, 2) => Some(Box::new(aoc_2018_5::part_2)),
        (2018, 6, 1) => Some(Box::new(aoc_2018_6::part_1)),
        (2018, 6, 2) => Some(Box::new(aoc_2018_6::part_2)),
        (2018, 7, 1) => Some(Box::new(aoc_2018_7::part_1)),
        (2018, 7, 2) => Some(Box::new(aoc_2018_7::part_2)),
        (2018, 8, 1) => Some(Box::new(aoc_2018_8::part_1)),
        (2018, 8, 2) => Some(Box::new(aoc_2018_8::part_2)),
        (2018, 9, 1) => Some(Box::new(aoc_2018_9::part_1)),
        (2018, 9, 2) => Some(Box::new(aoc_2018_9::part_2)),
        (2018, 10, 1) => Some(Box::new(aoc_2018_10::part_1)),
        (2018, 10, 2) => Some(Box::new(aoc_2018_10::part_2)),
        (2018, 11, 1) => Some(Box::new(aoc_2018_11::part_1)),
        (2018, 11, 2) => Some(Box::new(aoc_2018_11::part_2)),
        (2018, 12, 1) => Some(Box::new(aoc_2018_12::part_1)),
        (2018, 12, 2) => Some(Box::new(aoc_2018_12::part_2)),
        (2018, 13, 1) => Some(Box::new(aoc_2018_13::part_1)),
        (2018, 13, 2) => Some(Box::new(aoc_2018_13::part_2)),
        (2018, 14, 1) => Some(Box::new(aoc_2018_14::part_1)),
        (2018, 14, 2) => Some(Box::new(aoc_2018_14::part_2)),
        (2018, 15, 1) => Some(Box::new(aoc_2018_15::part_1)),
        (2018, 15, 2) => Some(Box::new(aoc_2018_15::part_2)),
        (2018, 16, 1) => Some(Box::new(aoc_2018_16::part_1)),
        (2018, 16, 2) => Some(Box::new(aoc_2018_16::part_2)),
        (2018, 17, 1) => Some(Box::new(aoc_2018_17::part_1)),
        (2018, 17, 2) => Some(Box::new(aoc_2018_17::part_2)),
        (2018, 18, 1) => Some(Box::new(aoc_2018_18::part_1)),
        (2018, 18, 2) => Some(Box::new(aoc_2018_18::part_2)),
        (2018, 19, 1) => Some(Box::new(aoc_2018_19::part_1)),
        (2018, 19, 2) => Some(Box::new(aoc_2018_19::part_2)),
        (2018, 20, 1) => Some(Box::new(aoc_2018_20::part_1)),
        (2018, 20, 2) => Some(Box::new(aoc_2018_20::part_2)),
        (2018, 22, 1) => Some(Box::new(aoc_2018_22::part_1)),
        (2018, 22, 2) => Some(Box::new(aoc_2018_22::part_2)),
        (2018, 23, 1) => Some(Box::new(aoc_2018_23::part_1)),
        (2018, 23, 2) => Some(Box::new(aoc_2018_23::part_2)),
        (2018, 24, 1) => Some(Box::new(aoc_2018_24::part_1)),
        (2018, 24, 2) => Some(Box::new(aoc_2018_24::part_2)),
        (2018, 25, 1) => Some(Box::new(aoc_2018_25::part_1)),
        (2019, 1, 1) => Some(Box::new(aoc_2019_1::part_1)),
        (2019, 1, 2) => Some(Box::new(aoc_2019_1::part_2)),
        (2019, 2, 1) => Some(Box::new(aoc_2019_2::part_1)),
        (2019, 2, 2) => Some(Box::new(aoc_2019_2::part_2)),
        (2019, 3, 1) => Some(Box::new(aoc_2019_3::part_1)),
        (2019, 3, 2) => Some(Box::new(aoc_2019_3::part_2)),
        (2019, 4, 1) => Some(Box::new(aoc_2019_4::part_1)),
        (2019, 4, 2) => Some(Box::new(aoc_2019_4::part_2)),
        (2019, 5, 1) => Some(Box::new(aoc_2019_5::part_1)),
        (2019, 5, 2) => Some(Box::new(aoc_2019_5::part_2)),
        (2019, 6, 1) => Some(Box::new(aoc_2019_6::part_1)),
        (2019, 6, 2) => Some(Box::new(aoc_2019_6::part_2)),
        (2019, 7, 1) => Some(Box::new(aoc_2019_7::part_1)),
        (2019, 7, 2) => Some(Box::new(aoc_2019_7::part_2)),
        (2019, 8, 1) => Some(Box::new(aoc_2019_8::part_1)),
        (2019, 8, 2) => Some(Box::new(aoc_2019_8::part_2)),
        (2019, 9, 1) => Some(Box::new(aoc_2019_9::part_1)),
        (2019, 9, 2) => Some(Box::new(aoc_2019_9::part_2)),
        (2019, 10, 1) => Some(Box::new(aoc_2019_10::part_1)),
        (2019, 10, 2) => Some(Box::new(aoc_2019_10::part_2)),
        (2019, 11, 1) => Some(Box::new(aoc_2019_11::part_1)),
        (2019, 11, 2) => Some(Box::new(aoc_2019_11::part_2)),
        (2019, 12, 1) => Some(Box::new(aoc_2019_12::part_1)),
        (2019, 12, 2) => Some(Box::new(aoc_2019_12::part_2)),
        (2019, 13, 1) => Some(Box::new(aoc_2019_13::part_1)),
        (2019, 13, 2) => Some(Box::new(aoc_2019_13::part_2)),
        (2019, 14, 1) => Some(Box::new(aoc_2019_14::part_1)),
        (2019, 14, 2) => Some(Box::new(aoc_2019_14::part_2)),
        (2019, 15, 1) => Some(Box::new(aoc_2019_15::part_1)),
        (2019, 15, 2) => Some(Box::new(aoc_2019_15::part_2)),
        (2019, 16, 1) => Some(Box::new(aoc_2019_16::part_1)),
        (2019, 16, 2) => Some(Box::new(aoc_2019_16::part_2)),
        (2019, 17, 1) => Some(Box::new(aoc_2019_17::part_1)),
        (2019, 17, 2) => Some(Box::new(aoc_2019_17::part_2)),
        (2019, 18, 1) => Some(Box::new(aoc_2019_18::part_1)),
        (2019, 18, 2) => Some(Box::new(aoc_2019_18::part_2)),
        (2019, 19, 1) => Some(Box::new(aoc_2019_19::part_1)),
        (2019, 19, 2) => Some(Box::new(aoc_2019_19::part_2)),
        (2019, 20, 1) => Some(Box::new(aoc_2019_20::part_1)),
        (2019, 20, 2) => Some(Box::new(aoc_2019_20::part_2)),
        (2019, 21, 1) => Some(Box::new(aoc_2019_21::part_1)),
        (2019, 21, 2) => Some(Box::new(aoc_2019_21::part_2)),
        (2019, 22, 1) => Some(Box::new(aoc_2019_22::part_1)),
        (2019, 22, 2) => Some(Box::new(aoc_2019_22::part_2)),
        (2019, 23, 1) => Some(Box::new(aoc_2019_23::part_1)),
        (2019, 23, 2) => Some(Box::new(aoc_2019_23::part_2)),
        (2019, 24, 1) => Some(Box::new(aoc_2019_24::part_1)),
        (2019, 24, 2) => Some(Box::new(aoc_2019_24::part_2)),
        (2019, 25, 1) => Some(Box::new(aoc_2019_25::part_1)),
        (2025, 1, 1) => Some(Box::new(aoc_2025_1::part_1)),
        (2025, 1, 2) => Some(Box::new(aoc_2025_1::part_2)),
        (2025, 2, 1) => Some(Box::new(aoc_2025_2::part_1)),
        (2025, 2, 2) => Some(Box::new(aoc_2025_2::part_2)),
        (2025, 3, 1) => Some(Box::new(aoc_2025_3::part_1)),
        (2025, 3, 2) => Some(Box::new(aoc_2025_3::part_2)),
        (2025, 4, 1) => Some(Box::new(aoc_2025_4::part_1)),
        (2025, 4, 2) => Some(Box::new(aoc_2025_4::part_2)),
        (2025, 5, 1) => Some(Box::new(aoc_2025_5::part_1)),
        (2025, 5, 2) => Some(Box::new(aoc_2025_5::part_2)),
        (2025, 6, 1) => Some(Box::new(aoc_2025_6::part_1)),
        (2025, 6, 2) => Some(Box::new(aoc_2025_6::part_2)),
        (2025, 7, 1) => Some(Box::new(aoc_2025_7::part_1)),
        (2025, 7, 2) => Some(Box::new(aoc_2025_7::part_2)),
        (2025, 8, 1) => Some(Box::new(aoc_2025_8::part_1)),
        (2025, 8, 2) => Some(Box::new(aoc_2025_8::part_2)),
        (2025, 9, 1) => Some(Box::new(aoc_2025_9::part_1)),
        (2025, 9, 2) => Some(Box::new(aoc_2025_9::part_2)),
        (2025, 10, 1) => Some(Box::new(aoc_2025_10::part_1)),
        (2025, 10, 2) => Some(Box::new(aoc_2025_10::part_2)),
        (2025, 11, 1) => Some(Box::new(aoc_2025_11::part_1)),
        (2025, 11, 2) => Some(Box::new(aoc_2025_11::part_2)),
        (2025, 12, 1) => Some(Box::new(aoc_2025_12::part_1)),
        _ => None,
    }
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
