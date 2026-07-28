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
    use itertools::Itertools;

    pub(super) fn part_1(input: &str) -> Result<u32> {
        // Input and example are all lowercase.

        let (doubles, triples) = input
            .lines()
            .map(has_double_or_triple)
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .fold((0, 0), |acc, t| (acc.0 + t.0 as u32, acc.1 + t.1 as u32));

        Ok(doubles * triples)
    }

    pub(super) fn part_2(input: &str) -> Result<String> {
        if let Some(common_letters) = input.lines().array_combinations().find_map(|[id, other]| {
            exactly_one_difference(id, other).map(|pos| {
                let mut common_letters = String::from(id);
                common_letters.remove(pos);

                common_letters
            })
        }) {
            Ok(common_letters)
        } else {
            Err(anyhow!("Cannot find pair with exactly one difference"))
        }
    }

    /// Checks whether the given ID has a letter that appears exactly twice or thrice.
    fn has_double_or_triple(id: &str) -> Result<(bool, bool)> {
        let mut frequencies = [0; 26];

        for ch in id.chars() {
            if !ch.is_ascii_lowercase() {
                return Err(anyhow!("Invalid ID: {}", id));
            }

            frequencies[(ch as u8 - b'a') as usize] += 1;
        }

        Ok((frequencies.contains(&2), frequencies.contains(&3)))
    }

    /// Checks whether the given IDs differ by exactly one letter.
    ///
    /// Returns the pos of the difference.
    fn exactly_one_difference(id: &str, other: &str) -> Option<usize> {
        if id.len() != other.len() {
            return None;
        }

        let mut first_difference = None;

        for ((index, ch_1), ch_2) in id.char_indices().zip(other.chars()) {
            if ch_1 != ch_2 {
                if first_difference.is_none() {
                    // First difference found.
                    first_difference = Some(index);
                } else {
                    // Second difference found.
                    return None;
                }
            }
        }

        first_difference
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"abcdef
bababc
abbcde
abcccd
aabcdd
abcdee
ababab";

            assert_eq!(part_1(input).unwrap(), 12);
        }

        #[test]
        fn example_2() {
            let input = r"abcde
fghij
klmno
pqrst
fguij
axcye
wvxyz";

            assert_eq!(part_2(input).unwrap(), "fgij");
        }
    }
}
