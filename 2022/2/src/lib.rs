use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::HashMap;

    use anyhow::{Context, Result};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        // Outcome score:
        //   A Z = 6,
        //   B X = 6,
        //   C Y = 6,
        //   A X = 3,
        //   B Y = 3,
        //   C Z = 3,
        //   A Y = 0,
        //   B Z = 0,
        //   C X = 0.
        // Shape score:
        //   X = 1,
        //   Y = 2,
        //   Z = 3.
        let round_score: HashMap<&str, u32> = HashMap::from([
            ("A X", 4),
            ("A Y", 8),
            ("A Z", 3),
            ("B X", 1),
            ("B Y", 5),
            ("B Z", 9),
            ("C X", 7),
            ("C Y", 2),
            ("C Z", 6),
        ]);

        input
            .lines()
            .try_fold(0, |acc, line| {
                round_score.get(line).map(|score| score + acc)
            })
            .context("Cannot get every round score")
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        // Outcome score:
        //   X = 0,
        //   Y = 3,
        //   Z = 6.
        // Shape score:
        //   A X = 3,
        //   A Y = 1,
        //   A Z = 2,
        //   B X = 1,
        //   B Y = 2,
        //   B Z = 3,
        //   C X = 2,
        //   C Y = 3,
        //   C Z = 1,
        let round_score: HashMap<&str, u32> = HashMap::from([
            ("A X", 3),
            ("A Y", 4),
            ("A Z", 8),
            ("B X", 1),
            ("B Y", 5),
            ("B Z", 9),
            ("C X", 2),
            ("C Y", 6),
            ("C Z", 7),
        ]);

        input
            .lines()
            .try_fold(0, |acc, line| {
                round_score.get(line).map(|score| score + acc)
            })
            .context("Cannot get every round score")
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"A Y
B X
C Z";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 15);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 12);
        }
    }
}
