use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::{HashMap, HashSet};

    use anyhow::Result;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        Ok(input
            .split_terminator("\n\n")
            .map(count_questions_with_at_least_one_yes)
            .sum())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        Ok(input
            .split_terminator("\n\n")
            .map(count_questions_with_all_yes)
            .sum())
    }

    fn count_questions_with_at_least_one_yes(responses: &str) -> usize {
        let questions_with_yes = responses
            .lines()
            .flat_map(|line| line.chars().filter(|ch| ch.is_ascii_lowercase()))
            .collect::<HashSet<_>>();

        questions_with_yes.len()
    }

    fn count_questions_with_all_yes(responses: &str) -> usize {
        let lines = responses.lines().collect::<Vec<_>>();

        let group_headcount = lines.len();
        let mut yes_answers: HashMap<char, usize> = Default::default();

        lines.into_iter().for_each(|line| {
            line.chars().for_each(|ch| {
                if ch.is_ascii_alphabetic() {
                    *yes_answers.entry(ch).or_default() += 1;
                }
            });
        });

        yes_answers
            .into_values()
            .filter(|value| *value == group_headcount)
            .count()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"abc

a
b
c

ab
ac

a
a
a
a

b";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 11);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 6);
        }
    }
}
