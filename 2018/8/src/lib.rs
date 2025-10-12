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

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let numbers = input
            .split_whitespace()
            .map(str::parse)
            .collect::<Result<Vec<_>, _>>()?;

        sum_metadata(&numbers)
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let numbers = input
            .split_whitespace()
            .map(str::parse)
            .collect::<Result<Vec<_>, _>>()?;

        value(&numbers)
    }

    fn sum_metadata(numbers: &[usize]) -> Result<usize> {
        Ok(sum_metadata_helper(numbers)?.0)
    }

    fn sum_metadata_helper(numbers: &[usize]) -> Result<(usize, &[usize])> {
        if numbers.len() < 2 {
            return Err(anyhow!("Invalid header"));
        }

        let children_count = numbers[0];
        let metadata_len = numbers[1];

        // Add children's metadata.
        let mut metadata_sum = 0;
        let mut numbers = &numbers[2..];
        for _ in 0..children_count {
            let (child_metadata_sum, remainder) = sum_metadata_helper(numbers)?;

            metadata_sum += child_metadata_sum;
            numbers = remainder;
        }

        // Add self metadata.
        if numbers.len() < metadata_len {
            return Err(anyhow!("Invalid metadata"));
        }
        metadata_sum += numbers.iter().take(metadata_len).sum::<usize>();

        // Return the sum and remainder of numbers.
        Ok((metadata_sum, &numbers[metadata_len..]))
    }

    fn value(numbers: &[usize]) -> Result<usize> {
        Ok(value_helper(numbers)?.0)
    }

    fn value_helper(numbers: &[usize]) -> Result<(usize, &[usize])> {
        if numbers.len() < 2 {
            return Err(anyhow!("Invalid header"));
        }

        let children_count = numbers[0];
        let metadata_len = numbers[1];

        // Calculate children values.
        let mut children_values = Vec::new();
        let mut numbers = &numbers[2..];
        for _ in 0..children_count {
            let (child_value, remainder) = value_helper(numbers)?;

            children_values.push(child_value);
            numbers = remainder;
        }

        // Determine value.
        if numbers.len() < metadata_len {
            return Err(anyhow!("Invalid metadata"));
        }
        let value = if children_count > 0 {
            numbers
                .iter()
                .take(metadata_len)
                .map(|index| {
                    if *index > 0 {
                        Ok(children_values.get(*index - 1).unwrap_or(&0))
                    } else {
                        Err(anyhow!("Invalid child index: 0"))
                    }
                })
                .sum::<Result<usize>>()?
        } else {
            numbers.iter().take(metadata_len).sum()
        };

        // Return the value and remainder of numbers.
        Ok((value, &numbers[metadata_len..]))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("2 3 0 3 10 11 12 1 1 0 1 99 2 1 1 2").unwrap(), 138);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2("2 3 0 3 10 11 12 1 1 0 1 99 2 1 1 2").unwrap(), 66);
        }
    }
}
