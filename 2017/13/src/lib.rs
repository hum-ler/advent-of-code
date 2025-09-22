use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::str::FromStr;

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let scanners = input
            .lines()
            .map(str::parse::<Scanner>)
            .collect::<Result<Vec<_>>>()?;

        Ok(scanners
            .iter()
            .filter(|&scanner| scanner.pos_at_time(scanner.depth) == 0)
            .map(Scanner::severity)
            .sum())
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let scanners = input
            .lines()
            .map(str::parse::<Scanner>)
            .collect::<Result<Vec<_>>>()?;

        for time in 1.. {
            if scanners
                .iter()
                .all(|scanner| scanner.pos_at_time(time + scanner.depth) != 0)
            {
                return Ok(time);
            }
        }

        unreachable!()
    }

    struct Scanner {
        depth: u32,
        range: u32,
    }

    impl FromStr for Scanner {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((depth, range)) = s.split_once(": ") else {
                return Err(anyhow!("Cannot split input into depth and range: {}", s));
            };

            let depth = depth.parse()?;
            let range = range.parse()?;

            Ok(Self { depth, range })
        }
    }

    impl Scanner {
        fn pos_at_time(&self, time: u32) -> u32 {
            // With a range of n, you can only take n - 1 steps from one end to the other.
            let steps = self.range - 1;

            if (time / steps) & 1 == 0 {
                // Moving away from 0.
                time % steps
            } else {
                // Moving towards 0.
                steps - time % steps
            }
        }

        fn severity(&self) -> u32 {
            self.depth * self.range
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"0: 3
1: 2
4: 4
6: 4";

            assert_eq!(part_1(input).unwrap(), 24);
        }

        #[test]
        fn example_2() {
            let input = r"0: 3
1: 2
4: 4
6: 4";

            assert_eq!(part_2(input).unwrap(), 10);
        }
    }
}
