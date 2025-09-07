use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Context, Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        iterate_look_and_say(input, 40)
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        iterate_look_and_say(input, 50)
    }

    fn iterate_look_and_say(input: &str, cycles: u8) -> Result<usize> {
        let mut sequence = input
            .chars()
            .map(|ch| {
                if ch.is_ascii_digit() {
                    ch.to_digit(10)
                        .map(|digit| digit as u8)
                        .context("Cannot convert char to digit")
                } else {
                    Err(anyhow!("Invalid input: {}", ch))
                }
            })
            .collect::<Result<Vec<_>>>()?;

        for _ in 0..cycles {
            sequence = look_and_say(&sequence);
        }

        Ok(sequence.len())
    }

    fn look_and_say(sequence: &[u8]) -> Vec<u8> {
        let (mut digits, remaining_count, remaining_digit) =
            sequence.iter().fold((Vec::new(), 0, 0), |acc, digit| {
                let (mut acc_digits, mut count, prev_digit) = acc;

                if *digit == prev_digit {
                    count += 1;
                } else {
                    if count > 0 {
                        // Collect the known digits.
                        acc_digits.push(count);
                        acc_digits.push(prev_digit);
                    }

                    // Reset counter.
                    count = 1;
                }

                (acc_digits, count, *digit)
            });
        if remaining_count > 0 {
            digits.push(remaining_count);
            digits.push(remaining_digit);
        }

        digits
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(iterate_look_and_say("1", 5).unwrap(), 6);
        }

        #[test]
        fn test_1() {
            assert_eq!(look_and_say(&[1]), [1, 1]);
            assert_eq!(look_and_say(&[1, 1]), [2, 1]);
            assert_eq!(look_and_say(&[2, 1]), [1, 2, 1, 1]);
            assert_eq!(look_and_say(&[1, 2, 1, 1]), [1, 1, 1, 2, 2, 1]);
            assert_eq!(look_and_say(&[1, 1, 1, 2, 2, 1]), [3, 1, 2, 2, 1, 1]);
        }
    }
}
