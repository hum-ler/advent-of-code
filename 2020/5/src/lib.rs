use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Context, Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let seat_ids = input
            .lines()
            .map(decode_seat_id)
            .collect::<Result<Vec<_>>>()?;

        seat_ids
            .into_iter()
            .max()
            .context("Cannot find max seat ID")
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let mut seat_ids = input
            .lines()
            .map(decode_seat_id)
            .collect::<Result<Vec<_>>>()?;

        seat_ids.sort_unstable();

        for window in seat_ids.windows(2) {
            if window[0] + 2 == window[1] {
                return Ok(window[0] + 1);
            }
        }

        Err(anyhow!(
            "Cannot find vacant seat between pair of occupied seats (IDs)"
        ))
    }

    fn decode_seat_id(seat_spec: &str) -> Result<u32> {
        if seat_spec.len() != 10 {
            bail!("Invalid seat spec len: {}", seat_spec.len());
        }

        let splits = seat_spec
            .chars()
            .map(Split::try_from)
            .collect::<Result<Vec<_>>>()?;

        let row = binary_search(&splits[..7]);
        let col = binary_search(&splits[7..]);

        Ok((row << 3) | col)
    }

    enum Split {
        FirstHalf,
        SecondHalf,
    }

    impl TryFrom<char> for Split {
        type Error = anyhow::Error;

        fn try_from(value: char) -> std::result::Result<Self, Self::Error> {
            match value {
                'F' | 'L' => Ok(Self::FirstHalf),
                'B' | 'R' => Ok(Self::SecondHalf),
                _ => Err(anyhow!("Invalid split: {}", value)),
            }
        }
    }

    fn binary_search(splits: &[Split]) -> u32 {
        // Shift the pos to the right only when we need to abandon the first half.
        splits.iter().enumerate().fold(0, |acc, (index, split)| {
            if let Split::SecondHalf = split {
                acc + 2u32.pow((splits.len() - index - 1) as u32)
            } else {
                acc
            }
        })
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(decode_seat_id("FBFBBFFRLR").unwrap(), 357);
            assert_eq!(decode_seat_id("BFFFBBFRRR").unwrap(), 567);
            assert_eq!(decode_seat_id("FFFBBBFRRR").unwrap(), 119);
            assert_eq!(decode_seat_id("BBFFBBFRLL").unwrap(), 820);
        }
    }
}
