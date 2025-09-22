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

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let mut banks = input
            .split_whitespace()
            .map(str::parse::<u32>)
            .collect::<Result<Vec<_>, _>>()?;

        let mut fingerprints = HashSet::new();

        while fingerprints.insert(banks.clone()) {
            banks = redistribute_blocks(banks)?;
        }

        Ok(fingerprints.len())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let mut banks = input
            .split_whitespace()
            .map(str::parse::<u32>)
            .collect::<Result<Vec<_>, _>>()?;

        let mut cycles = 0;
        let mut fingerprints = HashMap::new();

        while !fingerprints.contains_key(&banks) {
            fingerprints.entry(banks.clone()).or_insert(cycles);

            banks = redistribute_blocks(banks)?;
            cycles += 1;
        }

        Ok(fingerprints.len() - fingerprints[&banks])
    }

    fn redistribute_blocks(mut banks: Vec<u32>) -> Result<Vec<u32>> {
        let Some(&max) = banks.iter().max() else {
            return Err(anyhow!("Cannot find max blocks: {:?}", banks));
        };
        let Some(pos) = banks.iter().position(|bank| *bank == max) else {
            return Err(anyhow!("Cannot find bank with max blocks: {}", max));
        };

        let len = banks.len();
        let banks_with_extra_block = (pos + 1..pos + 1 + max as usize % len)
            .map(|index| index % len)
            .collect::<Vec<_>>();
        let divided_blocks = max / len as u32;

        banks[pos] = 0;
        banks.iter_mut().enumerate().for_each(|(index, bank)| {
            if banks_with_extra_block.contains(&index) {
                *bank += divided_blocks + 1;
            } else {
                *bank += divided_blocks;
            }
        });

        Ok(banks)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("0 2 7 0").unwrap(), 5);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2("0 2 7 0").unwrap(), 4);
        }
    }
}
