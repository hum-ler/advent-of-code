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
        // If there is a gap in front and we can land safely, we jump.

        // !A || !B || !C && D
        let script = r"NOT A J
NOT B T
OR T J
NOT C T
OR T J
AND D J
WALK
";

        let mut intcode = input.parse::<Intcode>()?;

        intcode
            .input_array
            .extend(script.bytes().map(|byte| byte as isize).collect::<Vec<_>>());
        intcode.run()?;

        if let Some(output) = intcode.output_array.last().copied()
            && output > 255
        {
            Ok(output)
        } else {
            Err(anyhow!("Cannot get program output"))
        }
    }

    pub(super) fn part_2(input: &str) -> Result<isize> {
        // The output of the program shows a single failing situation that needs to be addressed.
        // Keep tweaking the script to expose all the failing situations. The final script must
        // cater for every situation:
        //  (i) must handle some islands that offer no safe landing if you jump too late;
        // (ii) must handle a 3-space gap.

        // (!B && !C && D && H) || !A
        let script = r"NOT B J
NOT C T
OR T J
AND D J
AND H J
NOT A T
OR T J
RUN
";

        let mut intcode = input.parse::<Intcode>()?;

        intcode
            .input_array
            .extend(script.bytes().map(|byte| byte as isize).collect::<Vec<_>>());
        intcode.run()?;

        if let Some(output) = intcode.output_array.last().copied()
            && output > 255
        {
            Ok(output)
        } else {
            Err(anyhow!("Cannot get program output"))
        }
    }
}
