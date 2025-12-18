use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::HashMap;

    use anyhow::{Result, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let starting_nums = input
            .split_terminator(',')
            .map(str::parse::<usize>)
            .collect::<Result<Vec<_>, _>>()?;

        let mut history = starting_nums
            .iter()
            .enumerate()
            // Skip the last starting num so that it will be considered "new" in the loop later on.
            .take(starting_nums.len() - 1)
            // Turns start at 1.
            .map(|(index, starting_num)| (*starting_num, index + 1))
            .collect::<HashMap<_, _>>();

        let Some(last_starting_num) = starting_nums.last() else {
            bail!("Cannot retrieve last starting num");
        };

        Ok((starting_nums.len()..)
            .take(2020 - starting_nums.len())
            .fold(*last_starting_num, |prev_num, prev_turn| {
                let next_num = if history.contains_key(&prev_num) {
                    prev_turn - history[&prev_num]
                } else {
                    0
                };

                *history.entry(prev_num).or_default() = prev_turn;

                next_num
            }))
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        // Switch to a Vec for history lookups and updates to be more performant.

        let starting_nums = input
            .split_terminator(',')
            .map(str::parse::<usize>)
            .collect::<Result<Vec<_>, _>>()?;

        // Init to 0 as gaps will be >= 1. Gaps will also be < 30000000.
        let mut history = vec![0; 30000000];

        for (index, starting_num) in starting_nums
            .iter()
            .enumerate()
            .take(starting_nums.len() - 1)
        {
            history[*starting_num] = index + 1;
        }

        let Some(last_starting_num) = starting_nums.last() else {
            bail!("Cannot retrieve last starting num");
        };

        Ok((starting_nums.len()..)
            .take(30000000 - starting_nums.len())
            .fold(*last_starting_num, |prev_num, prev_turn| {
                let next_num = if history[prev_num] == 0 {
                    0
                } else {
                    prev_turn - history[prev_num]
                };

                history[prev_num] = prev_turn;

                next_num
            }))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("0,3,6").unwrap(), 436);
            assert_eq!(part_1("1,3,2").unwrap(), 1);
            assert_eq!(part_1("2,1,3").unwrap(), 10);
            assert_eq!(part_1("1,2,3").unwrap(), 27);
            assert_eq!(part_1("2,3,1").unwrap(), 78);
            assert_eq!(part_1("3,2,1").unwrap(), 438);
            assert_eq!(part_1("3,1,2").unwrap(), 1836);
        }

        #[test]
        #[ignore = "slow"]
        fn example_2() {
            assert_eq!(part_2("0,3,6").unwrap(), 175594);
            assert_eq!(part_2("1,3,2").unwrap(), 2578);
            assert_eq!(part_2("2,1,3").unwrap(), 3544142);
            assert_eq!(part_2("1,2,3").unwrap(), 261214);
            assert_eq!(part_2("2,3,1").unwrap(), 6895259);
            assert_eq!(part_2("3,2,1").unwrap(), 18);
            assert_eq!(part_2("3,1,2").unwrap(), 362);
        }
    }
}
