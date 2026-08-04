use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{collections::HashMap, sync::OnceLock};

    use anyhow::{Result, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        input.lines().map(combine_first_and_last_digits).sum()
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        input
            .lines()
            .map(combine_first_and_last_digits_from_text)
            .sum()
    }

    fn combine_first_and_last_digits(input: &str) -> Result<u32> {
        let Some(first_digit) = input
            .chars()
            .find(|ch| ch.is_numeric())
            .and_then(|ch| ch.to_digit(10))
        else {
            bail!("Cannot find first digit");
        };
        let Some(last_digit) = input
            .chars()
            .rfind(|ch| ch.is_numeric())
            .and_then(|ch| ch.to_digit(10))
        else {
            bail!("Cannot find last digit");
        };

        Ok(first_digit * 10 + last_digit)
    }

    /// {text => digit}
    static LOOKUP: OnceLock<HashMap<&str, u32>> = OnceLock::new();

    fn combine_first_and_last_digits_from_text(input: &str) -> Result<u32> {
        if !input.is_ascii() {
            bail!("Cannot slice non-ASCII text");
        }

        let lookup = LOOKUP.get_or_init(init_lookup);

        let Some(first_digit) = (0..input.len()).find_map(|index| {
            lookup
                .keys()
                .find(|&key| input[index..].starts_with(key))
                .and_then(|key| lookup.get(key))
        }) else {
            bail!("Cannot find first digit");
        };
        let Some(last_digit) = (0..input.len()).rev().find_map(|index| {
            lookup
                .keys()
                .find(|&key| input[..=index].ends_with(key))
                .and_then(|key| lookup.get(key))
        }) else {
            bail!("Cannot find last digit");
        };

        Ok(first_digit * 10 + last_digit)
    }

    fn init_lookup() -> HashMap<&'static str, u32> {
        HashMap::from([
            ("1", 1),
            ("one", 1),
            ("2", 2),
            ("two", 2),
            ("3", 3),
            ("three", 3),
            ("4", 4),
            ("four", 4),
            ("5", 5),
            ("five", 5),
            ("6", 6),
            ("six", 6),
            ("7", 7),
            ("seven", 7),
            ("8", 8),
            ("eight", 8),
            ("9", 9),
            ("nine", 9),
        ])
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = "1abc2
pqr3stu8vwx
a1b2c3d4e5f
treb7uchet";

            assert_eq!(part_1(input).unwrap(), 142);
        }

        #[test]
        fn example_2() {
            let input = "two1nine
eightwothree
abcone2threexyz
xtwone3four
4nineeightseven2
zoneight234
7pqrstsixteen";

            assert_eq!(part_2(input).unwrap(), 281);
        }
    }
}
