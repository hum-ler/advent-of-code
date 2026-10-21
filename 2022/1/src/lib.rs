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

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let calories = input
            .split_terminator("\n\n")
            .map(|food| food.lines().map(str::parse::<u32>).sum::<Result<u32, _>>())
            .collect::<Result<Vec<_>, _>>()?;

        calories
            .into_iter()
            .max()
            .context("Cannot get max calories")
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let mut calories = input
            .split_terminator("\n\n")
            .map(|food| food.lines().map(str::parse::<u32>).sum::<Result<u32, _>>())
            .collect::<Result<Vec<_>, _>>()?;
        if calories.len() < 3 {
            bail!("Not enough elves, calories must be len 3 or longer");
        }

        calories.sort_unstable_by_key(|&a| std::cmp::Reverse(a));

        Ok(calories.into_iter().take(3).sum())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"1000
2000
3000

4000

5000
6000

7000
8000
9000

10000";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 24000);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 45000);
        }
    }
}
