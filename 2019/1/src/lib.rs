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

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let modules = input
            .lines()
            .map(str::parse::<u32>)
            .collect::<Result<Vec<_>, _>>()?;

        modules
            .into_iter()
            .map(|module| {
                (module / 3)
                    .checked_sub(2)
                    .with_context(|| format!("Invalid overflow (underflow): {}", module))
            })
            .sum()
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let modules = input
            .lines()
            .map(str::parse::<u32>)
            .collect::<Result<Vec<_>, _>>()?;

        Ok(modules
            .into_iter()
            .map(|module| {
                let mut cumulative_fuel = (module / 3).saturating_sub(2);
                let mut extra_fuel = cumulative_fuel;

                while extra_fuel > 0 {
                    extra_fuel = (extra_fuel / 3).saturating_sub(2);
                    cumulative_fuel += extra_fuel;
                }

                cumulative_fuel
            })
            .sum())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("12").unwrap(), 2);
            assert_eq!(part_1("14").unwrap(), 2);
            assert_eq!(part_1("1969").unwrap(), 654);
            assert_eq!(part_1("100756").unwrap(), 33583);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2("14").unwrap(), 2);
            assert_eq!(part_2("1969").unwrap(), 966);
            assert_eq!(part_2("100756").unwrap(), 50346);
        }
    }
}
