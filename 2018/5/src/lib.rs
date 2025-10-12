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
        reduce(input)
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        ('a'..='z')
            .map(|ch| {
                let polymer = input.replace([ch, ch.to_ascii_uppercase()], "");

                reduce(&polymer)
            })
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .min()
            .ok_or(anyhow!("Cannot find shortest reduction"))
    }

    /// Reduces the polymer and returns the final size.
    fn reduce(polymer: &str) -> Result<usize> {
        let mut reduced_polymer = Vec::new();

        for ch in polymer.chars() {
            if !ch.is_ascii_alphabetic() {
                return Err(anyhow!("Invalid unit: {}", ch));
            }

            if let Some(prev_ch) = reduced_polymer.last()
                && ch != *prev_ch
                && ch.eq_ignore_ascii_case(prev_ch)
            {
                reduced_polymer.pop();
            } else {
                reduced_polymer.push(ch);
            }
        }

        Ok(reduced_polymer.len())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("aA").unwrap(), 0);
            assert_eq!(part_1("abBA").unwrap(), 0);
            assert_eq!(part_1("abAB").unwrap(), 4);
            assert_eq!(part_1("aabAAB").unwrap(), 6);
            assert_eq!(part_1("dabAcCaCBAcCcaDA").unwrap(), 10);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2("dabAcCaCBAcCcaDA").unwrap(), 4);
        }
    }
}
