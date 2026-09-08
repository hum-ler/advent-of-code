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

    pub(super) fn part_1(input: &str) -> Result<u64> {
        let equations = input
            .lines()
            .map(str::parse::<Equation>)
            .collect::<Result<Vec<_>>>()?;

        Ok(equations
            .into_iter()
            .filter(|equation| equation.is_possible_from_add_mul())
            .map(|equation| equation.test_value)
            .sum())
    }

    pub(super) fn part_2(input: &str) -> Result<u64> {
        let equations = input
            .lines()
            .map(str::parse::<Equation>)
            .collect::<Result<Vec<_>>>()?;

        Ok(equations
            .into_iter()
            .filter(|equation| equation.is_possible_from_add_mul_concat())
            .map(|equation| equation.test_value)
            .sum())
    }

    struct Equation {
        test_value: u64,
        nums: Vec<u64>,
    }

    impl std::str::FromStr for Equation {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((test_value, nums)) = s.split_once(": ") else {
                bail!("Cannot split input into test value and nums: {}", s);
            };

            let test_value = test_value.parse()?;

            let nums = nums
                .split_whitespace()
                .map(str::parse)
                .collect::<Result<Vec<_>, _>>()?;

            Ok(Self { test_value, nums })
        }
    }

    impl Equation {
        fn is_possible_from_add_mul(&self) -> bool {
            if self.nums.is_empty() {
                return false;
            }

            if self.nums.len() == 1 {
                return self.test_value == self.nums[0];
            }

            Self::is_possible_from_add_mul_helper(self.test_value, self.nums[0], &self.nums[1..])
        }

        fn is_possible_from_add_mul_helper(test_value: u64, acc: u64, nums_left: &[u64]) -> bool {
            if acc > test_value {
                return false;
            }

            if nums_left.is_empty() {
                return test_value == acc;
            }

            let num = nums_left[0];
            let nums_left = &nums_left[1..];

            Self::is_possible_from_add_mul_helper(test_value, acc + num, nums_left)
                || Self::is_possible_from_add_mul_helper(test_value, acc * num, nums_left)
        }

        fn is_possible_from_add_mul_concat(&self) -> bool {
            if self.nums.is_empty() {
                return false;
            }

            if self.nums.len() == 1 {
                return self.test_value == self.nums[0];
            }

            Self::is_possible_from_add_mul_concat_helper(
                self.test_value,
                self.nums[0],
                &self.nums[1..],
            )
        }

        fn is_possible_from_add_mul_concat_helper(
            test_value: u64,
            acc: u64,
            nums_left: &[u64],
        ) -> bool {
            if acc > test_value {
                return false;
            }

            if nums_left.is_empty() {
                return test_value == acc;
            }

            let num = nums_left[0];
            let nums_left = &nums_left[1..];

            Self::is_possible_from_add_mul_concat_helper(test_value, acc + num, nums_left)
                || Self::is_possible_from_add_mul_concat_helper(test_value, acc * num, nums_left)
                || Self::is_possible_from_add_mul_concat_helper(
                    test_value,
                    Self::concat(acc, num),
                    nums_left,
                )
        }

        fn concat(num: u64, other: u64) -> u64 {
            num * 10u64.pow(other.ilog10() + 1) + other
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "190: 10 19
3267: 81 40 27
83: 17 5
156: 15 6
7290: 6 8 6 15
161011: 16 10 13
192: 17 8 14
21037: 9 7 18 13
292: 11 6 16 20";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 3749);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 11387);
        }
    }
}
