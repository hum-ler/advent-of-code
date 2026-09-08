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

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let (mut left_list, mut right_list) = parse_input_into_lists(input)?;

        left_list.sort_unstable();
        right_list.sort_unstable();

        Ok(left_list
            .into_iter()
            .zip(right_list)
            .map(|(left, right)| left.abs_diff(right))
            .sum())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let (left_list, right_list) = parse_input_into_lists(input)?;

        Ok(left_list
            .into_iter()
            .map(|left| left as usize * right_list.iter().filter(|&right| *right == left).count())
            .sum())
    }

    fn parse_input_into_lists(input: &str) -> Result<(Vec<u32>, Vec<u32>)> {
        Ok(input
            .lines()
            .map(parse_row)
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .unzip())
    }

    fn parse_row(input: &str) -> Result<(u32, u32)> {
        let Some((left, right)) = input.split_once("   ") else {
            bail!("Cannot split input into left and right: {}", input);
        };

        let left = left.parse()?;
        let right = right.parse()?;

        Ok((left, right))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "3   4
4   3
2   5
1   3
3   9
3   3";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 11);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 31);
        }
    }
}
