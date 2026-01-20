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
        let positions = input
            .split_terminator(',')
            .map(str::parse::<u32>)
            .collect::<Result<Vec<_>, _>>()?;

        min_fuel_constant_rate(&positions)
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let positions = input
            .split_terminator(',')
            .map(str::parse::<u32>)
            .collect::<Result<Vec<_>, _>>()?;

        min_fuel_quadratic_rate(&positions)
    }

    fn min_fuel_constant_rate(positions: &[u32]) -> Result<u32> {
        let Some(&min_pos) = positions.iter().min() else {
            bail!("Cannot find min pos");
        };
        let Some(&max_pos) = positions.iter().max() else {
            bail!("Cannot find max pos");
        };

        (min_pos..=max_pos)
            .map(|align_pos| positions.iter().map(|pos| pos.abs_diff(align_pos)).sum())
            .min()
            .ok_or_else(|| anyhow!("Cannot find min fuel (constant rate)"))
    }

    fn min_fuel_quadratic_rate(positions: &[u32]) -> Result<u32> {
        let Some(&min_pos) = positions.iter().min() else {
            bail!("Cannot find min pos");
        };
        let Some(&max_pos) = positions.iter().max() else {
            bail!("Cannot find max pos");
        };

        (min_pos..=max_pos)
            .map(|align_pos| {
                positions
                    .iter()
                    .map(|pos| {
                        let abs_diff = pos.abs_diff(align_pos);

                        // Summation of n.
                        abs_diff * (abs_diff + 1) / 2
                    })
                    .sum()
            })
            .min()
            .ok_or_else(|| anyhow!("Cannot find min fuel (quadratic rate)"))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("16,1,2,0,4,2,7,1,2,14").unwrap(), 37);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2("16,1,2,0,4,2,7,1,2,14").unwrap(), 168);
        }
    }
}
