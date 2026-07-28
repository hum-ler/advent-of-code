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
    use itertools::{Itertools, MinMaxResult};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let spreadsheet = input
            .lines()
            .map(|line| {
                line.split_whitespace()
                    .map(str::parse::<u32>)
                    .collect::<Result<Vec<_>, _>>()
            })
            .collect::<Result<Vec<_>, _>>()?;

        spreadsheet
            .into_iter()
            .map(|row| match row.iter().minmax() {
                MinMaxResult::MinMax(min, max) => Ok(max - min),
                _ => Err(anyhow!("Cannot get minmax from row: {:?}", row)),
            })
            .sum()
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let spreadsheet = input
            .lines()
            .map(|line| {
                line.split_whitespace()
                    .map(str::parse::<u32>)
                    .collect::<Result<Vec<_>, _>>()
            })
            .collect::<Result<Vec<_>, _>>()?;

        spreadsheet
            .into_iter()
            .map(|row| {
                row.into_iter().array_combinations().find_map(|[a, b]| {
                    if a.is_multiple_of(b) {
                        Some(a / b)
                    } else if b.is_multiple_of(a) {
                        Some(b / a)
                    } else {
                        None
                    }
                })
            })
            .sum::<Option<u32>>()
            .ok_or(anyhow!("Cannot find divisible values for every row"))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"5 1 9 5
7 5 3
2 4 6 8";

            assert_eq!(part_1(input).unwrap(), 18);
        }

        #[test]
        fn example_2() {
            let input = r"5 9 2 8
9 4 7 3
3 8 6 5";

            assert_eq!(part_2(input).unwrap(), 9);
        }
    }
}
