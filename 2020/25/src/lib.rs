use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

mod solution {
    use anyhow::{Result, bail};

    pub(super) fn part_1(input: &str) -> Result<u64> {
        let (public_key_1, public_key_2) = parse_input_into_public_keys(input)?;

        let loop_size_1 = find_loop_size(7, public_key_1);

        Ok(do_loops(public_key_2, loop_size_1))
    }

    fn parse_input_into_public_keys(input: &str) -> Result<(u64, u64)> {
        let lines = input.lines().collect::<Vec<_>>();
        if lines.len() != 2 {
            bail!("Invalid input: {}", input);
        }

        let public_key_1 = lines[0].parse()?;
        let public_key_2 = lines[1].parse()?;

        Ok((public_key_1, public_key_2))
    }

    fn find_loop_size(subject_num: u64, target: u64) -> usize {
        let mut value = 1;
        let mut loop_size = 0;

        while value != target {
            value = (value * subject_num) % 20201227;

            loop_size += 1;
        }

        loop_size
    }

    fn do_loops(subject_num: u64, loop_size: usize) -> u64 {
        let mut value = 1;

        for _ in 0..loop_size {
            value = (value * subject_num) % 20201227;
        }

        value
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"5764801
17807724";

            assert_eq!(part_1(input).unwrap(), 14897079);
        }
    }
}
