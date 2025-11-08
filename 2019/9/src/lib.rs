use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Context, Result};

    use aoc_2019_intcode::Intcode;

    pub(super) fn part_1(input: &str) -> Result<isize> {
        let mut intcode = input.parse::<Intcode>()?;

        intcode.input_array.push(1);

        intcode.run()?;

        intcode
            .output_array
            .last()
            .copied()
            .context("Cannot get BOOST keycode")
    }

    pub(super) fn part_2(input: &str) -> Result<isize> {
        let mut intcode = input.parse::<Intcode>()?;

        intcode.input_array.push(2);

        intcode.run()?;

        intcode
            .output_array
            .first()
            .copied()
            .context("Cannot get coords of distress signal")
    }
}
