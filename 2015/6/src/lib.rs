use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::str::FromStr;

    use anyhow::{Result, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let instructions = input
            .lines()
            .map(str::parse)
            .collect::<Result<Vec<Instruction>>>()?;

        // Just brute force it.
        let mut grid = vec![vec![false; 1000]; 1000];
        for instruction in instructions {
            grid.iter_mut()
                .take(instruction.bottom_right.0 + 1)
                .skip(instruction.top_left.0)
                .for_each(|row| {
                    row.iter_mut()
                        .take(instruction.bottom_right.1 + 1)
                        .skip(instruction.top_left.1)
                        .for_each(|light| match instruction.op {
                            Op::TurnOn => *light = true,
                            Op::TurnOff => *light = false,
                            Op::Toggle => *light = !*light,
                        });
                });
        }

        Ok(grid.into_iter().flatten().filter(|light| *light).count())
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let instructions = input
            .lines()
            .map(str::parse)
            .collect::<Result<Vec<Instruction>>>()?;

        // Just brute force it.
        let mut grid = vec![vec![0u32; 1000]; 1000];
        for instruction in instructions {
            grid.iter_mut()
                .take(instruction.bottom_right.0 + 1)
                .skip(instruction.top_left.0)
                .for_each(|row| {
                    row.iter_mut()
                        .take(instruction.bottom_right.1 + 1)
                        .skip(instruction.top_left.1)
                        .for_each(|brightness| match instruction.op {
                            Op::TurnOn => *brightness += 1,
                            Op::TurnOff => *brightness = brightness.saturating_sub(1),
                            Op::Toggle => *brightness += 2,
                        });
                });
        }

        Ok(grid.into_iter().flatten().sum())
    }

    enum Op {
        TurnOn,
        TurnOff,
        Toggle,
    }

    struct Instruction {
        op: Op,
        top_left: (usize, usize),
        bottom_right: (usize, usize),
    }

    impl FromStr for Instruction {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let op = if s.starts_with("turn on ") {
                Op::TurnOn
            } else if s.starts_with("turn off ") {
                Op::TurnOff
            } else if s.starts_with("toggle ") {
                Op::Toggle
            } else {
                bail!("Invalid input: {}", s);
            };

            let tokens = s.split_whitespace().collect::<Vec<_>>();

            let (top_left, bottom_right) = match tokens.len() {
                4 => (
                    Self::coord_from_str(tokens[1])?,
                    Self::coord_from_str(tokens[3])?,
                ),
                5 => (
                    Self::coord_from_str(tokens[2])?,
                    Self::coord_from_str(tokens[4])?,
                ),
                _ => bail!("Invalid input: {}", s),
            };

            Ok(Self {
                op,
                top_left,
                bottom_right,
            })
        }
    }

    impl Instruction {
        fn coord_from_str(input: &str) -> Result<(usize, usize)> {
            let Some((row, col)) = input.split_once(',') else {
                bail!("Cannot split input into row and col: {}", input);
            };

            let row = row.parse()?;
            let col = col.parse()?;

            Ok((row, col))
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("turn on 0,0 through 999,999").unwrap(), 1000000);
            assert_eq!(part_1("toggle 0,0 through 999,0").unwrap(), 1000);
            assert_eq!(part_1("turn off 499,499 through 500,500").unwrap(), 0);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2("turn on 0,0 through 0,0").unwrap(), 1);
            assert_eq!(part_2("toggle 0,0 through 999,999").unwrap(), 2000000);
        }
    }
}
