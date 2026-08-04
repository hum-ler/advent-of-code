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

    pub(super) fn part_1(input: &str) -> Result<i32> {
        let seqs = input
            .lines()
            .map(|line| {
                line.split_whitespace()
                    .map(str::parse::<i32>)
                    .collect::<Result<Vec<_>, _>>()
            })
            .collect::<Result<Vec<_>, _>>()?;

        seqs.into_iter()
            .map(|seq| forward_extrapolate(&seq))
            .sum::<Option<_>>()
            .context("Cannot extrapolate every seq")
    }

    pub(super) fn part_2(input: &str) -> Result<i32> {
        let seqs = input
            .lines()
            .map(|line| {
                line.split_whitespace()
                    .map(str::parse::<i32>)
                    .collect::<Result<Vec<_>, _>>()
            })
            .collect::<Result<Vec<_>, _>>()?;

        seqs.into_iter()
            .map(|seq| backward_extrapolate(&seq))
            .sum::<Option<_>>()
            .context("Cannot extrapolate every seq")
    }

    fn forward_extrapolate(seq: &[i32]) -> Option<i32> {
        let mut seq = seq.to_owned();
        let mut lasts = Vec::new();

        while seq.iter().any(|d| *d != 0) {
            lasts.push(seq.last().copied()?);

            seq = seq
                .windows(2)
                .map(|window| window[1] - window[0])
                .collect::<Vec<_>>();
        }

        Some(lasts.into_iter().sum())
    }

    fn backward_extrapolate(seq: &[i32]) -> Option<i32> {
        let mut seq = seq.to_owned();
        let mut firsts = Vec::new();

        while seq.iter().any(|d| *d != 0) {
            firsts.push(seq.first().copied()?);

            seq = seq
                .windows(2)
                .map(|window| window[1] - window[0])
                .collect::<Vec<_>>();
        }

        firsts.into_iter().rev().reduce(|acc, d| d - acc)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "0 3 6 9 12 15
1 3 6 10 15 21
10 13 16 21 30 45";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 114);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 2);
        }
    }
}
