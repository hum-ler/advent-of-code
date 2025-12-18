use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{cmp::Ordering, collections::HashSet};

    use anyhow::{Context, Result};
    use itertools::{Itertools, MinMaxResult};

    pub(super) fn part_1(input: &str) -> Result<u64> {
        let numbers = input
            .lines()
            .map(str::parse)
            .collect::<Result<Vec<_>, _>>()?;

        first_invalid_number(&numbers, 25).context("Cannot find any invalid number")
    }

    pub(super) fn part_2(input: &str) -> Result<u64> {
        let numbers = input
            .lines()
            .map(str::parse)
            .collect::<Result<Vec<_>, _>>()?;

        find_encryption_weakness(&numbers, 25).context("Cannot find encryption weakness")
    }

    fn first_invalid_number(numbers: &[u64], preamble_size: usize) -> Option<u64> {
        if numbers.len() <= preamble_size {
            return None;
        }

        for window in numbers.windows(preamble_size + 1) {
            let sums = window[0..preamble_size]
                .iter()
                .tuple_combinations()
                .map(|(preamble_number_1, preamble_number_2)| preamble_number_1 + preamble_number_2)
                .collect::<HashSet<_>>();

            if !sums.contains(&window[preamble_size]) {
                return Some(window[preamble_size]);
            }
        }

        None
    }

    fn find_encryption_weakness(numbers: &[u64], preamble_size: usize) -> Option<u64> {
        let target_sum = first_invalid_number(numbers, preamble_size)?;

        // start_index and end_index marks out the contiguous range.
        for start_index in 0..numbers.len() - 1 {
            let mut cumulative_sum = numbers[start_index];

            for end_index in start_index + 1..numbers.len() {
                cumulative_sum += numbers[end_index];

                match cumulative_sum.cmp(&target_sum) {
                    Ordering::Equal => match numbers[start_index..=end_index].iter().minmax() {
                        MinMaxResult::OneElement(num) => return Some(2 * num),
                        MinMaxResult::MinMax(min, max) => return Some(min + max),
                        MinMaxResult::NoElements => unreachable!(),
                    },
                    Ordering::Greater => break,
                    Ordering::Less => continue,
                }
            }
        }

        None
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const NUMBERS: [u64; 20] = [
            35, 20, 15, 25, 47, 40, 62, 55, 65, 95, 102, 117, 150, 182, 127, 219, 299, 277, 309,
            576,
        ];

        #[test]
        fn example_1() {
            assert_eq!(first_invalid_number(&NUMBERS, 5).unwrap(), 127);
        }

        #[test]
        fn example_2() {
            assert_eq!(find_encryption_weakness(&NUMBERS, 5).unwrap(), 62);
        }
    }
}
