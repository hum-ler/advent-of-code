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

    pub(super) fn part_1(input: &str) -> Result<String> {
        let recipes = input.parse()?;

        Ok(sequence_after(recipes))
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        recipes_before(input)
    }

    fn sequence_after(recipes: usize) -> String {
        let mut scoreboard = vec![3, 7];

        let mut elf_1_ptr = 0;
        let mut elf_2_ptr = 1;

        while scoreboard.len() < recipes + 10 {
            let new_recipe = scoreboard[elf_1_ptr] + scoreboard[elf_2_ptr];
            if new_recipe >= 10 {
                scoreboard.push(1);
                scoreboard.push(new_recipe % 10);
            } else {
                scoreboard.push(new_recipe);
            }

            elf_1_ptr = (elf_1_ptr + 1 + scoreboard[elf_1_ptr]) % scoreboard.len();
            elf_2_ptr = (elf_2_ptr + 1 + scoreboard[elf_2_ptr]) % scoreboard.len();
        }

        scoreboard
            .into_iter()
            .skip(recipes)
            .take(10)
            .map(|recipe| recipe.to_string())
            .collect()
    }

    fn recipes_before(sequence: &str) -> Result<usize> {
        let Some(sequence) = sequence
            .chars()
            .map(|ch| ch.to_digit(10).map(|digit| digit as usize))
            .collect::<Option<Vec<_>>>()
        else {
            return Err(anyhow!("Cannot convert sequence to digits"));
        };
        let sequence_len = sequence.len();

        let mut scoreboard = vec![3, 7];

        let mut elf_1_ptr = 0;
        let mut elf_2_ptr = 1;

        loop {
            let new_recipe = scoreboard[elf_1_ptr] + scoreboard[elf_2_ptr];
            if new_recipe >= 10 {
                scoreboard.push(1);
                scoreboard.push(new_recipe % 10);
            } else {
                scoreboard.push(new_recipe);
            }

            let scoreboard_len = scoreboard.len();

            // Check for ...XXXXX? == XXXXX.
            if new_recipe >= 10
                && scoreboard_len > sequence_len + 1
                && scoreboard[scoreboard_len - sequence_len - 1..scoreboard_len - 1] == sequence
            {
                return Ok(scoreboard_len - sequence_len - 1);
            }

            // Check for ...XXXXX == XXXXX.
            if scoreboard_len > sequence_len
                && scoreboard[scoreboard_len - sequence_len..] == sequence
            {
                return Ok(scoreboard_len - sequence_len);
            }

            elf_1_ptr = (elf_1_ptr + 1 + scoreboard[elf_1_ptr]) % scoreboard_len;
            elf_2_ptr = (elf_2_ptr + 1 + scoreboard[elf_2_ptr]) % scoreboard_len;
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(sequence_after(9), "5158916779");
            assert_eq!(sequence_after(5), "0124515891");
            assert_eq!(sequence_after(18), "9251071085");
            assert_eq!(sequence_after(2018), "5941429882");
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2("51589").unwrap(), 9);
            assert_eq!(part_2("01245").unwrap(), 5);
            assert_eq!(part_2("92510").unwrap(), 18);
            assert_eq!(part_2("59414").unwrap(), 2018);
        }
    }
}
