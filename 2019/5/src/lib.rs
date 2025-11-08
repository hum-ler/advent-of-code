use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Context, Result, bail};

    use aoc_2019_intcode::Intcode;

    pub(super) fn part_1(input: &str) -> Result<isize> {
        let mut intcode = input.parse::<Intcode>()?;

        intcode.input_array.push(1);
        intcode.run()?;

        if intcode.output_array.is_empty() {
            bail!("Output is empty");
        }
        if intcode
            .output_array
            .iter()
            .take(intcode.output_array.len() - 1)
            .any(|code| *code != 0)
        {
            bail!("Unsuccessful test: {:?}", intcode.output_array);
        }

        intcode
            .output_array
            .last()
            .copied()
            .context("Cannot get diagnostic code")
    }

    pub(super) fn part_2(input: &str) -> Result<isize> {
        let mut intcode = input.parse::<Intcode>()?;

        intcode.input_array.push(5);
        intcode.run()?;

        if intcode.output_array.len() != 1 {
            bail!("Incorrect output: {:?}", intcode.output_array);
        }

        intcode
            .output_array
            .first()
            .copied()
            .context("Cannot get diagnostic code")
    }
}
