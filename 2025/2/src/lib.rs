use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::range::RangeInclusive;

    use anyhow::{Result, bail};

    pub(super) fn part_1(input: &str) -> Result<u64> {
        let ranges = parse_input_into_ranges(input)?;

        Ok(ranges
            .into_iter()
            .flat_map(invalid_ids_that_are_repeated_twice)
            .sum())
    }

    pub(super) fn part_2(input: &str) -> Result<u64> {
        let ranges = parse_input_into_ranges(input)?;

        Ok(ranges
            .into_iter()
            .flat_map(invalid_ids_that_are_repeated_n)
            .sum())
    }

    fn parse_input_into_ranges(input: &str) -> Result<Vec<RangeInclusive<u64>>> {
        input
            .split_terminator(',')
            .map(|token| {
                let Some((start, last)) = token.split_once('-') else {
                    bail!("Cannot split input into start and last: {}", token);
                };

                let start = start.parse()?;
                let last = last.parse()?;

                Ok((start..=last).into())
            })
            .collect()
    }

    fn invalid_ids_that_are_repeated_twice(range: RangeInclusive<u64>) -> Vec<u64> {
        range
            .into_iter()
            .filter(|id| is_repeated_twice(*id))
            .collect()
    }

    /// Checks whether the given num is some seq of digits repeated twice.
    fn is_repeated_twice(num: u64) -> bool {
        let digits = num.ilog10() + 1;

        // Compare the 2 halves if we can split equally (num of digits is even).
        digits & 1 == 0 && {
            let split = 10u64.pow(digits / 2);

            num / split == num % split
        }
    }

    fn invalid_ids_that_are_repeated_n(range: RangeInclusive<u64>) -> Vec<u64> {
        range.into_iter().filter(|id| is_repeated_n(*id)).collect()
    }

    /// Checks whether the given num is some seq of digits repeated at least twice.
    fn is_repeated_n(num: u64) -> bool {
        // Split num into individual digits.
        let digits_len = num.ilog10() + 1;
        let digits = (0..digits_len)
            .rev()
            .map(|exp| (num / 10u64.pow(exp)) % 10)
            .collect::<Vec<_>>();

        // Check whether we can divide the digits into identical chunks.
        for size in 1..=digits_len / 2 {
            if digits_len.is_multiple_of(size) {
                let first_chunk = &digits[0..size as usize];

                if digits
                    .chunks(size as usize)
                    .all(|chunk| chunk == first_chunk)
                {
                    return true;
                }
            }
        }

        false
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 1227775554);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 4174379265);
        }
    }
}
