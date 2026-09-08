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

    use anyhow::Result;

    pub(super) fn part_1(input: &str) -> Result<u64> {
        count_stones(input, 25)
    }

    pub(super) fn part_2(input: &str) -> Result<u64> {
        count_stones(input, 75)
    }

    fn count_stones(input: &str, blinks: u8) -> Result<u64> {
        let stones = input
            .split_whitespace()
            .map(str::parse::<u64>)
            .collect::<Result<Vec<_>, _>>()?;

        let mut cache = Default::default();

        Ok(stones
            .into_iter()
            .map(|stone| count_stones_helper(stone, blinks, &mut cache))
            .sum())
    }

    fn count_stones_helper(
        stone: u64,
        blinks_left: u8,
        cache: &mut HashMap<(u64, u8), u64>,
    ) -> u64 {
        if blinks_left == 0 {
            return 1;
        }

        if let Some(cached) = cache.get(&(stone, blinks_left)) {
            return *cached;
        }

        let arrangement = match stone {
            0 => vec![1],
            d if d.ilog10() & 1 == 1 => {
                let pivot = 10u64.pow(d.ilog10().div_ceil(2));

                vec![stone / pivot, stone % pivot]
            }
            _ => vec![stone * 2024],
        };

        let stones = arrangement
            .into_iter()
            .map(|stone| count_stones_helper(stone, blinks_left - 1, cache))
            .sum();

        *cache.entry((stone, blinks_left)).or_insert(stones)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1_a() {
            assert_eq!(count_stones("0 1 10 99 999", 1).unwrap(), 7);
        }

        #[test]
        fn example_1_b() {
            assert_eq!(part_1("125 17").unwrap(), 55312);
        }
    }
}
