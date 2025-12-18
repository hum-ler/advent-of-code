use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Result, bail};
    use itertools::Itertools;

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let entries = input
            .lines()
            .map(str::parse::<u32>)
            .collect::<Result<Vec<_>, _>>()?;

        let Some((entry_1, entry_2)) = entries
            .iter()
            .tuple_combinations()
            .find(|&(entry_1, entry_2)| *entry_1 + *entry_2 == 2020)
        else {
            bail!("Cannot find entries that add up to 2020");
        };

        Ok(entry_1 * entry_2)
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let entries = input
            .lines()
            .map(str::parse::<u32>)
            .collect::<Result<Vec<_>, _>>()?;

        let Some((entry_1, entry_2, entry_3)) = entries
            .iter()
            .tuple_combinations()
            .find(|&(entry_1, entry_2, entry_3)| *entry_1 + *entry_2 + *entry_3 == 2020)
        else {
            bail!("Cannot find entries that add up to 2020");
        };

        Ok(entry_1 * entry_2 * entry_3)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"1721
979
366
299
675
1456";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 514579);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 241861950);
        }
    }
}
