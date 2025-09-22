use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::HashSet;

    use anyhow::Result;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        Ok(input.lines().filter(|&line| no_duplicates(line)).count())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        Ok(input.lines().filter(|&line| no_anagrams(line)).count())
    }

    fn no_duplicates(passphrase: &str) -> bool {
        let mut words = HashSet::new();

        passphrase.split_whitespace().all(|word| words.insert(word))
    }

    fn no_anagrams(passphrase: &str) -> bool {
        let mut freqs = HashSet::new();

        passphrase
            .split_whitespace()
            .map(ascii_lowercase_freq)
            .all(|freq| {
                if let Some(freq) = freq {
                    freqs.insert(freq)
                } else {
                    false
                }
            })
    }

    type AsciiLowercaseFreq = [usize; 26];

    /// Counts the different lowercase letters in the given word.
    fn ascii_lowercase_freq(word: &str) -> Option<AsciiLowercaseFreq> {
        let mut freq = AsciiLowercaseFreq::default();

        for ch in word.chars() {
            if ch.is_ascii_lowercase() {
                freq[(ch as u8 - b'a') as usize] += 1;
            } else {
                return None;
            }
        }

        Some(freq)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("aa bb cc dd ee").unwrap(), 1);
            assert_eq!(part_1("aa bb cc dd aa").unwrap(), 0);
            assert_eq!(part_1("aa bb cc dd aaa").unwrap(), 1);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2("abcde fghij").unwrap(), 1);
            assert_eq!(part_2("abcde xyz ecdab").unwrap(), 0);
            assert_eq!(part_2("a ab abc abd abf abj").unwrap(), 1);
            assert_eq!(part_2("iiii oiii ooii oooi oooo").unwrap(), 1);
            assert_eq!(part_2("oiii ioii iioi iiio").unwrap(), 0);
        }
    }
}
