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

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let Some(mut sequence) = input
            .chars()
            .map(|ch| ch.to_digit(10))
            .collect::<Option<Vec<_>>>()
        else {
            return Err(anyhow!("Cannot parse sequence from input: {}", input));
        };

        if let Some(first_digit) = sequence.first() {
            sequence.push(*first_digit);
        } else {
            return Err(anyhow!(
                "Cannot get first digit from sequence: {:?}",
                sequence
            ));
        }

        Ok(sequence
            .windows(2)
            .filter_map(|window| matches!(window, [a, b] if a== b).then_some(window[0]))
            .sum())
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let Some(sequence) = input
            .chars()
            .map(|ch| ch.to_digit(10))
            .collect::<Option<Vec<_>>>()
        else {
            return Err(anyhow!("Cannot parse sequence from input: {}", input));
        };

        if sequence.len() & 1 != 0 {
            return Err(anyhow!("Sequence len is not even: {}", sequence.len()));
        }

        let first_half = &sequence[..sequence.len() / 2];
        let second_half = &sequence[sequence.len() / 2..];

        Ok(first_half
            .iter()
            .zip(second_half)
            .filter_map(|(a, b)| (a == b).then_some(2 * a))
            .sum())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("1122").unwrap(), 3);
            assert_eq!(part_1("1111").unwrap(), 4);
            assert_eq!(part_1("1234").unwrap(), 0);
            assert_eq!(part_1("91212129").unwrap(), 9);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2("1212").unwrap(), 6);
            assert_eq!(part_2("1221").unwrap(), 0);
            assert_eq!(part_2("123425").unwrap(), 4);
            assert_eq!(part_2("123123").unwrap(), 12);
            assert_eq!(part_2("12131415").unwrap(), 4);
        }
    }
}
