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

    pub(super) fn part_1(input: &str) -> Result<u64> {
        let seeds = input
            .lines()
            .map(str::parse::<u64>)
            .collect::<Result<Vec<_>, _>>()?;

        Ok(seeds
            .into_iter()
            .map(|mut secret| {
                for _ in 0..2000 {
                    secret = evolve(secret);
                }

                secret
            })
            .sum())
    }

    pub(super) fn part_2(input: &str) -> Result<u64> {
        let seeds = input
            .lines()
            .map(str::parse::<u64>)
            .collect::<Result<Vec<_>, _>>()?;

        let mut change_seq_to_total_bananas: HashMap<ChangeSeq, u64> = Default::default();

        seeds
            .into_iter()
            .map(get_change_seq_to_bananas)
            .for_each(|map| {
                map.into_iter().for_each(|(change_seq, bananas)| {
                    *change_seq_to_total_bananas.entry(change_seq).or_default() += bananas;
                })
            });

        change_seq_to_total_bananas
            .into_values()
            .max()
            .context("Cannot find max total bananas")
    }

    fn evolve(secret: u64) -> u64 {
        let secret = mix_and_prune(secret << 6, secret);
        let secret = mix_and_prune(secret >> 5, secret);
        mix_and_prune(secret << 11, secret)
    }

    fn mix_and_prune(value: u64, other: u64) -> u64 {
        (value ^ other) % 16777216
    }

    type ChangeSeq = [i8; 4];

    fn get_change_seq_to_bananas(seed: u64) -> HashMap<ChangeSeq, u64> {
        let prices = (0..2001) // seed + 2000 generated secrets
            .scan(seed, |state, _| {
                let output = *state % 10;

                *state = evolve(*state);

                Some(output)
            })
            .collect::<Vec<_>>();

        let changes = prices
            .array_windows()
            .map(|[a, b]| *b as i8 - *a as i8) // safe because modulo 10
            .collect::<Vec<_>>();

        changes
            .array_windows()
            .enumerate()
            .rev()
            .map(|(index, &[a, b, c, d])| ([a, b, c, d], prices[index + 4]))
            .collect()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = "1
10
100
2024";

            assert_eq!(part_1(input).unwrap(), 37327623);
        }

        #[test]
        fn example_2() {
            let input = "1
2
3
2024";

            assert_eq!(part_2(input).unwrap(), 23);
        }
    }
}
