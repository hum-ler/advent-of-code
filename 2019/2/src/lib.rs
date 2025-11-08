use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Result, anyhow};

    use aoc_2019_intcode::Intcode;

    pub(super) fn part_1(input: &str) -> Result<isize> {
        let mut intcode = input.parse::<Intcode>()?;

        intcode.set(1, 12);
        intcode.set(2, 2);

        intcode.run()?;

        Ok(intcode.get(0))
    }

    pub(super) fn part_2(input: &str) -> Result<isize> {
        let intcode = input.parse::<Intcode>()?;

        for noun in 0..=99 {
            for verb in 0..=99 {
                let mut intcode = intcode.clone();

                intcode.set(1, noun);
                intcode.set(2, verb);

                intcode.run()?;

                if intcode.get(0) == 19690720 {
                    return Ok(100 * noun + verb);
                }
            }
        }

        Err(anyhow!("Cannot find noun + verb pair"))
    }
}
