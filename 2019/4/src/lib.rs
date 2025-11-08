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

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let (start, end) = input
            .split_once('-')
            .with_context(|| format!("Cannot split input into start and end: {}", input))?;

        let start = start.parse::<u32>()?;
        let end = end.parse::<u32>()?;

        Ok((start..=end).filter(is_possible_password).count())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let (start, end) = input
            .split_once('-')
            .with_context(|| format!("Cannot split input into start and end: {}", input))?;

        let start = start.parse::<u32>()?;
        let end = end.parse::<u32>()?;

        Ok((start..=end)
            .filter(is_possible_password_with_standalone_double)
            .count())
    }

    fn number_to_digits(number: &u32) -> Vec<u32> {
        if number == &0 {
            return vec![0];
        }

        let mut number = *number;
        let mut digits = Vec::new();
        loop {
            digits.push(number % 10);
            number /= 10;

            if number == 0 {
                break;
            }
        }
        digits.reverse();

        digits
    }

    fn is_possible_password(number: &u32) -> bool {
        let digits = number_to_digits(number);

        let mut has_double = false;
        for window in digits.windows(2) {
            match *window {
                [x, y] if x == y => has_double = true,
                [x, y] if x > y => return false,
                _ => {}
            }
        }

        has_double
    }

    fn is_possible_password_with_standalone_double(number: &u32) -> bool {
        let mut digits = number_to_digits(number);

        // Pad with non-single-digit.
        digits.insert(0, u32::MAX);
        digits.push(u32::MAX);

        let mut has_double = false;
        for window in digits.windows(4) {
            match *window {
                [a, b, c, d] if a != b && b == c && c != d => has_double = true,
                [_, x, y, _] if x > y => return false,
                _ => {}
            }
        }

        has_double
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert!(is_possible_password(&122345));
            assert!(is_possible_password(&111123));
            assert!(!is_possible_password(&135679));
            assert!(is_possible_password(&111111));
            assert!(!is_possible_password(&223450));
            assert!(!is_possible_password(&123789));
        }

        #[test]
        fn example_2() {
            assert!(is_possible_password_with_standalone_double(&112233));
            assert!(!is_possible_password_with_standalone_double(&123444));
            assert!(is_possible_password_with_standalone_double(&111122));
        }
    }
}
