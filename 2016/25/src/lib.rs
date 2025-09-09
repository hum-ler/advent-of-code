use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

mod solution {
    use anyhow::Result;

    use aoc_2016_assembunny::{Computer, ProgramOutput, REGISTER_A};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let computer = input.parse::<Computer>()?;

        for index in 1.. {
            let mut computer = computer.clone();
            computer.registers[REGISTER_A] = index;

            match computer.run_with_output(10) {
                ProgramOutput::MaxOutputLenReached(x)
                    if x == vec![0, 1, 0, 1, 0, 1, 0, 1, 0, 1] =>
                {
                    return Ok(index as u32);
                }
                _ => {}
            }
        }

        unreachable!()
    }
}
