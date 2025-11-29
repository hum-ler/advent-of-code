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

    pub(super) fn part_1(input: &str) -> Result<u64> {
        let banks = parse_input_into_banks(input)?;

        banks.into_iter().map(|bank| largest_joltage(bank, 2)).sum()
    }

    pub(super) fn part_2(input: &str) -> Result<u64> {
        let banks = parse_input_into_banks(input)?;

        banks
            .into_iter()
            .map(|bank| largest_joltage(bank, 12))
            .sum()
    }

    fn parse_input_into_banks(input: &str) -> Result<Vec<Vec<u32>>> {
        input
            .lines()
            .map(|line| {
                line.chars()
                    .map(|ch| ch.to_digit(10))
                    .collect::<Option<Vec<_>>>()
            })
            .collect::<Option<Vec<_>>>()
            .context("Cannot convert input into banks")
    }

    fn largest_joltage(bank: Vec<u32>, batteries_to_turn_on: usize) -> Result<u64> {
        if bank.len() < batteries_to_turn_on {
            bail!("Bank is too short");
        }

        // Init the required num of digits from the back end of bank.
        let mut largest_joltage_digits = vec![0; batteries_to_turn_on];
        largest_joltage_digits.copy_from_slice(&bank[bank.len() - batteries_to_turn_on..]);

        // Scan through the remaining digits in the bank (from right to left), and propagate the
        // largest value down largest_joltage_digit (from left to right).
        bank[..bank.len() - batteries_to_turn_on]
            .iter()
            .rev()
            .for_each(|digit| {
                if *digit >= largest_joltage_digits[0] {
                    let snapshot = largest_joltage_digits.clone();

                    // Write the first digit.
                    largest_joltage_digits[0] = *digit;

                    // Shift the prev digit to the next pos if it is larger or equal.
                    let mut index = 0;

                    while index < batteries_to_turn_on - 1 && snapshot[index] >= snapshot[index + 1]
                    {
                        largest_joltage_digits[index + 1] = snapshot[index];
                        index += 1;
                    }
                }
            });

        Ok(largest_joltage_digits
            .into_iter()
            .fold(0, |acc, digit| acc * 10 + digit as u64))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"987654321111111
811111111111119
234234234234278
818181911112111";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 357);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 3121910778619);
        }
    }
}
