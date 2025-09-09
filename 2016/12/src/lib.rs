use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::Result;

    use aoc_2016_assembunny::{Computer, REGISTER_A, REGISTER_C};

    pub(super) fn part_1(input: &str) -> Result<i32> {
        let mut computer = input.parse::<Computer>()?;

        computer.run();

        Ok(computer.registers[REGISTER_A])
    }

    pub(super) fn part_2(input: &str) -> Result<i32> {
        let mut computer = input.parse::<Computer>()?;
        computer.registers[REGISTER_C] = 1;

        computer.run();

        Ok(computer.registers[REGISTER_A])
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"cpy 41 a
inc a
inc a
dec a
jnz a 2
dec a";

            assert_eq!(part_1(input).unwrap(), 42);
        }
    }
}
