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

    use anyhow::{Context, Result};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        start_of_packet(input).context("Cannot find start of packet marker")
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        start_of_message(input).context("Cannot find start of message marker")
    }

    /// Finds the position *after* the first marker consisting of unique characters.
    fn unique_chars(datastream: &str, marker_size: usize) -> Option<usize> {
        let datastream = datastream.chars().collect::<Vec<_>>();

        // Does not check for end of stream!
        datastream
            .windows(marker_size)
            .position(|window| HashSet::<&char>::from_iter(window).len() == marker_size)
            .map(|position| position + marker_size)
    }

    fn start_of_packet(datastream: &str) -> Option<usize> {
        unique_chars(datastream, 4)
    }

    fn start_of_message(datastream: &str) -> Option<usize> {
        unique_chars(datastream, 14)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("mjqjpqmgbljsphdztnvjfqwrcgsmlb").unwrap(), 7);
            assert_eq!(part_1("bvwbjplbgvbhsrlpgdmjqwftvncz").unwrap(), 5);
            assert_eq!(part_1("nppdvjthqldpwncqszvftbrmjlhg").unwrap(), 6);
            assert_eq!(part_1("nznrnfrfntjfmvfwmzdfjlvtqnbhcprsg").unwrap(), 10);
            assert_eq!(part_1("zcfzfwzzqfrljwzlrfnpqdbhtmscgvjw").unwrap(), 11);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2("mjqjpqmgbljsphdztnvjfqwrcgsmlb").unwrap(), 19);
            assert_eq!(part_2("bvwbjplbgvbhsrlpgdmjqwftvncz").unwrap(), 23);
            assert_eq!(part_2("nppdvjthqldpwncqszvftbrmjlhg").unwrap(), 23);
            assert_eq!(part_2("nznrnfrfntjfmvfwmzdfjlvtqnbhcprsg").unwrap(), 29);
            assert_eq!(part_2("zcfzfwzzqfrljwzlrfnpqdbhtmscgvjw").unwrap(), 26);
        }
    }
}
