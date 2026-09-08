use std::fmt::Display;

use anyhow::Result;

mod keypad_seq;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Result, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        complexity(input, 3)
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        complexity(input, 26)
    }

    fn complexity(input: &str, directional_pads: usize) -> Result<usize> {
        if !input.is_ascii() {
            bail!("Input is not ASCII");
        }

        let codes = input.lines().collect::<Vec<_>>();

        let mut cache = Default::default();

        codes
            .iter()
            .map(|code| {
                let Some(numeric_part) = code.strip_suffix('A') else {
                    bail!("Cannot extract numeric part from code: {}", code);
                };

                let numeric_part = numeric_part.parse::<usize>()?;

                // The code is assured to be a number followed by an 'A'.

                let shortest_seq_len =
                    crate::keypad_seq::shortest_seq_len(code, directional_pads, &mut cache)?;

                Ok(numeric_part * shortest_seq_len)
            })
            .sum()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = "029A
980A
179A
456A
379A";

            assert_eq!(part_1(input).unwrap(), 126384);
        }
    }
}
