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

    pub(super) fn part_1(input: &str) -> Result<String> {
        let mut digits = input
            .chars()
            .map(|ch| ch.to_digit(10).map(|d| d as i32))
            .collect::<Option<Vec<_>>>()
            .with_context(|| format!("Cannot convert input to digits: {}", input))?;

        for _ in 0..100 {
            digits = fft_phase(digits);
        }

        Ok(digits.into_iter().take(8).map(|d| d.to_string()).collect())
    }

    pub(super) fn part_2(input: &str) -> Result<String> {
        let digits = input
            .chars()
            .map(|ch| ch.to_digit(10).map(|d| d as i32))
            .collect::<Option<Vec<_>>>()
            .with_context(|| format!("Cannot convert input to digits: {}", input))?;

        let offset = digits[..7]
            .iter()
            .copied()
            .reduce(|acc, d| acc * 10 + d)
            .context("Cannot determine offset")?;

        let mut digits = digits.repeat(10000);

        for _ in 0..100 {
            digits = fft_phase(digits);
        }

        Ok(digits
            .into_iter()
            .skip(offset as usize)
            .take(8)
            .map(|d| d.to_string())
            .collect())
    }

    fn pattern(index: usize) -> impl Iterator<Item = i32> {
        [0].repeat(index + 1)
            .into_iter()
            .chain([1].repeat(index + 1))
            .chain([0].repeat(index + 1))
            .chain([-1].repeat(index + 1))
            .cycle()
            .skip(1)
    }

    fn fft_phase(digits: Vec<i32>) -> Vec<i32> {
        (0..digits.len())
            .map(|index| {
                pattern(index)
                    .zip(digits.iter())
                    .map(|(p, d)| p * d)
                    .sum::<i32>()
                    .abs()
                    % 10
            })
            .collect()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(
                part_1("80871224585914546619083218645595").unwrap(),
                "24176176"
            );
            assert_eq!(
                part_1("19617804207202209144916044189917").unwrap(),
                "73745418"
            );
            assert_eq!(
                part_1("69317163492948606335995924319873").unwrap(),
                "52432133"
            );
        }

        #[test]
        #[ignore = "no solution"]
        fn example_2() {
            assert_eq!(
                part_2("03036732577212944063491565474664").unwrap(),
                "84462026"
            );
            assert_eq!(
                part_2("02935109699940807407585447034323").unwrap(),
                "78725270"
            );
            assert_eq!(
                part_2("03081770884921959731165446850517").unwrap(),
                "53553731"
            );
        }
    }
}
