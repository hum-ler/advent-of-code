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

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let octopuses = parse_input_into_octopuses(input)?;

        Ok(run_steps(octopuses, 100))
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let octopuses = parse_input_into_octopuses(input)?;

        Ok(run_until_sync(octopuses))
    }

    #[derive(Debug)]
    /// Represents the state of an octopus.
    enum Octopus {
        /// Octopus carries the curr energy level.
        Level(u8),

        /// Octopus is charged and ready to flash.
        Charged,

        /// Octopus has flashed and ready to be reset to Level(0).
        Flashed,
    }

    /// 10 x 10 [Octopus]es in row-major order.
    type Octopuses = [Octopus; 100];

    fn parse_input_into_octopuses(input: &str) -> Result<Octopuses> {
        if !input.is_ascii() {
            bail!("Invalid input (not ASCII): {}", input);
        }

        if input.lines().count() != 10 {
            bail!("Invalid input (expected 10 rows): {}", input);
        }

        if input.lines().any(|line| line.len() != 10) {
            bail!("Invalid input (not a square): {}", input);
        }

        input
            .lines()
            .flat_map(|line| {
                line.bytes().map(|byte| {
                    let digit = byte - b'0';

                    if (0..=9).contains(&digit) {
                        Ok(Octopus::Level(digit))
                    } else {
                        Err(anyhow!("Invalid input (not a digit): {}", byte as char))
                    }
                })
            })
            .collect::<Result<Vec<_>>>()?
            .try_into()
            .map_err(|v| anyhow!("Cannot convert Vec to array: {:?}", v))
    }

    fn step(octopuses: &mut Octopuses) -> u32 {
        // Helper fn that incs the energy level of an octopus.
        let inc_energy = |octopus: &mut Octopus| match octopus {
            Octopus::Level(9) => *octopus = Octopus::Charged,
            Octopus::Level(level) => *level += 1,
            _ => {}
        };

        // Inc the energy level of every octopus.
        octopuses.iter_mut().for_each(inc_energy);

        // Flash each charged octopuses one by one until none are left.
        while let Some(index) = octopuses
            .iter()
            .position(|octopus| matches!(octopus, Octopus::Charged))
        {
            octopuses[index] = Octopus::Flashed;

            adjacent_indices(index)
                .into_iter()
                .for_each(|index| inc_energy(&mut octopuses[index]));
        }

        // Count flashes and reset energy level to 0.
        let mut flashes = 0;

        octopuses.iter_mut().for_each(|octopus| {
            if let Octopus::Flashed = octopus {
                flashes += 1;

                *octopus = Octopus::Level(0);
            }
        });

        flashes
    }

    fn adjacent_indices(index: usize) -> Vec<usize> {
        let (row, col) = (index / 10, index % 10);

        let mut adjacent_indices = Vec::new();

        if row > 0 {
            adjacent_indices.push(index - 10);
        }
        if row > 0 && col < 9 {
            adjacent_indices.push(index - 9);
        }
        if col < 9 {
            adjacent_indices.push(index + 1);
        }
        if row < 9 && col < 9 {
            adjacent_indices.push(index + 11);
        }
        if row < 9 {
            adjacent_indices.push(index + 10);
        }
        if row < 9 && col > 0 {
            adjacent_indices.push(index + 9);
        }
        if col > 0 {
            adjacent_indices.push(index - 1);
        }
        if row > 0 && col > 0 {
            adjacent_indices.push(index - 11);
        }

        adjacent_indices
    }

    fn run_steps(mut octopuses: Octopuses, steps: usize) -> u32 {
        let mut flashes = 0;

        for _ in 0..steps {
            flashes += step(&mut octopuses);
        }

        flashes
    }

    fn run_until_sync(mut octopuses: Octopuses) -> usize {
        let mut steps = 1;

        while step(&mut octopuses) != 100 {
            steps += 1;
        }

        steps
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"5483143223
2745854711
5264556173
6141336146
6357385478
4167524645
2176841721
6882881134
4846848554
5283751526";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 1656);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 195);
        }
    }
}
