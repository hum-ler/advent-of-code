use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<i32> {
        let changes = input
            .lines()
            .map(parse_instruction_to_change)
            .collect::<Result<Vec<_>>>()?;

        // (horizontal_pos, depth)
        let final_pos = changes
            .into_iter()
            .fold((0, 0), |acc, change| (acc.0 - change.0, acc.1 - change.1));

        Ok(final_pos.0 * final_pos.1)
    }

    pub(super) fn part_2(input: &str) -> Result<i32> {
        let changes = input
            .lines()
            .map(parse_instruction_to_change)
            .collect::<Result<Vec<_>>>()?;

        // (horizontal_pos, depth, aim)
        let final_pos = changes.into_iter().fold((0, 0, 0), |acc, change| {
            if change.0 != 0 {
                (acc.0 - change.0, acc.1 + acc.2 * change.0, acc.2)
            } else {
                (acc.0, acc.1, acc.2 - change.1)
            }
        });

        Ok(final_pos.0 * final_pos.1)
    }

    /// (horizontal_pos, depth_or_aim)
    type Change = (i32, i32);

    fn parse_instruction_to_change(instruction: &str) -> Result<Change> {
        if instruction.starts_with("down ") {
            let Some(change) = instruction.strip_prefix("down ") else {
                bail!("Cannot extract change from input: {}", instruction);
            };

            let change = change.parse()?;

            Ok((0, change))
        } else if instruction.starts_with("up ") {
            let Some(change) = instruction.strip_prefix("up ") else {
                bail!("Cannot extract change from input: {}", instruction);
            };

            let change = change.parse::<i32>()?;

            Ok((0, -change))
        } else if instruction.starts_with("forward ") {
            let Some(change) = instruction.strip_prefix("forward ") else {
                bail!("Cannot extract change from input: {}", instruction);
            };

            let change = change.parse()?;

            Ok((change, 0))
        } else {
            Err(anyhow!("Invalid instruction: {}", instruction))
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"forward 5
down 5
forward 8
up 3
down 8
forward 2";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 150);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 900);
        }
    }
}
