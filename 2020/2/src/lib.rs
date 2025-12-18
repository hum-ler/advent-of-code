use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::ops::RangeInclusive;

    use anyhow::{Result, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let passwords = input
            .lines()
            .map(Password::try_from)
            .collect::<Result<Vec<_>>>()?;

        Ok(passwords
            .into_iter()
            .filter(|password| password.contains_letter_count())
            .count())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let passwords = input
            .lines()
            .map(Password::try_from)
            .collect::<Result<Vec<_>>>()?;

        Ok(passwords
            .into_iter()
            .filter(|password| password.contains_letter_at_pos())
            .count())
    }

    struct Password<'a> {
        letter_count_or_pos: RangeInclusive<usize>,
        letter: char,
        password: &'a str,
    }

    impl<'a> TryFrom<&'a str> for Password<'a> {
        type Error = anyhow::Error;

        fn try_from(value: &'a str) -> std::result::Result<Self, Self::Error> {
            let Some((policy, password)) = value.split_once(": ") else {
                bail!("Cannot split input into policy and password: {}", value);
            };

            let Some((letter_count, letter)) = policy.split_once(' ') else {
                bail!(
                    "Cannot split input into letter count and letter: {}",
                    policy
                );
            };

            let Some(letter) = letter.chars().next() else {
                bail!("Cannot extract letter from input: {}", letter);
            };

            let Some((start, end)) = letter_count.split_once('-') else {
                bail!("Cannot split input into start and end: {}", letter_count);
            };

            let start = start.parse()?;
            let end = end.parse()?;
            let letter_count_or_pos = start..=end;

            Ok(Self {
                letter_count_or_pos,
                letter,
                password,
            })
        }
    }

    impl Password<'_> {
        fn contains_letter_count(&self) -> bool {
            let actual_count = self
                .password
                .chars()
                .filter(|ch| *ch == self.letter)
                .count();

            self.letter_count_or_pos.contains(&actual_count)
        }

        fn contains_letter_at_pos(&self) -> bool {
            let char_at_first_pos = if *self.letter_count_or_pos.start() > 0 {
                self.password
                    .chars()
                    .nth(self.letter_count_or_pos.start() - 1)
            } else {
                None
            };
            let char_at_second_pos = if *self.letter_count_or_pos.end() > 0 {
                self.password
                    .chars()
                    .nth(self.letter_count_or_pos.end() - 1)
            } else {
                None
            };

            char_at_first_pos.is_some_and(|ch| ch == self.letter)
                ^ char_at_second_pos.is_some_and(|ch| ch == self.letter)
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"1-3 a: abcde
1-3 b: cdefg
2-9 c: ccccccccc";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 2);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 1);
        }
    }
}
