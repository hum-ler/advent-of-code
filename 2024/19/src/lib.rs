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

    use anyhow::{Result, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let (towels, designs) = parse_input_into_towels_and_designs(input)?;

        let mut cache = Default::default();

        Ok(designs
            .into_iter()
            .filter(|design| count_combinations(design, &towels, &mut cache) > 0)
            .count())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let (towels, designs) = parse_input_into_towels_and_designs(input)?;

        let mut cache = Default::default();

        Ok(designs
            .into_iter()
            .map(|design| count_combinations(design, &towels, &mut cache))
            .sum())
    }

    fn parse_input_into_towels_and_designs(input: &str) -> Result<(Vec<&str>, Vec<&str>)> {
        let Some((towels, designs)) = input.split_once("\n\n") else {
            bail!("Cannot split input into towels and designs: {}", input);
        };

        let towels = towels.split_terminator(", ").collect::<Vec<_>>();

        let designs = designs.lines().collect::<Vec<_>>();

        Ok((towels, designs))
    }

    fn count_combinations<'a>(
        design: &'a str,
        towels: &[&str],
        cache: &mut HashMap<&'a str, usize>,
    ) -> usize {
        if let Some(cached) = cache.get(&design) {
            return *cached;
        }

        if design.is_empty() {
            return 1;
        }

        let suffixes = towels
            .iter()
            .filter_map(|towel| design.strip_prefix(towel))
            .collect::<Vec<_>>();

        if suffixes.is_empty() {
            return 0;
        }

        let combinations = suffixes
            .into_iter()
            .map(|suffix| count_combinations(suffix, towels, cache))
            .sum();

        *cache.entry(design).or_insert(combinations)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "r, wr, b, g, bwu, rb, gb, br

brwrr
bggr
gbbr
rrbgbr
ubwu
bwurrg
brgr
bbrgwb";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 6);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 16);
        }
    }
}
