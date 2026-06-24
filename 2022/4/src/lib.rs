use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::range::RangeInclusive;

    use anyhow::{Result, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let pairs = input
            .lines()
            .map(parse_input_into_ranges)
            .collect::<Result<Vec<_>>>()?;

        Ok(pairs
            .into_iter()
            .filter(|(left, right)| either_is_subset(left, right))
            .count())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let pairs = input
            .lines()
            .map(parse_input_into_ranges)
            .collect::<Result<Vec<_>>>()?;

        Ok(pairs
            .into_iter()
            .filter(|(left, right)| intersects(left, right))
            .count())
    }

    fn parse_input_into_ranges(input: &str) -> Result<(RangeInclusive<u8>, RangeInclusive<u8>)> {
        let Some((left, right)) = input.split_once(',') else {
            bail!("Cannot split input into left and right sections: {}", input);
        };

        let left = parse_sections_into_range(left)?;
        let right = parse_sections_into_range(right)?;

        Ok((left, right))
    }

    fn parse_sections_into_range(sections: &str) -> Result<RangeInclusive<u8>> {
        let Some((start, last)) = sections.split_once('-') else {
            bail!("Cannot split sections into start and last: {}", sections);
        };

        let start = start.parse()?;
        let last = last.parse()?;

        Ok(RangeInclusive { start, last })
    }

    /// Checks whether either range is a subset of the other.
    ///
    /// Returns true if left is a subset of right, or if right is a subset of left.
    fn either_is_subset(left: &RangeInclusive<u8>, right: &RangeInclusive<u8>) -> bool {
        (left.contains(&right.start) && left.contains(&right.last))
            || (right.contains(&left.start) && right.contains(&left.last))
    }

    /// Checks whether the given ranges intersect each other.
    fn intersects(left: &RangeInclusive<u8>, right: &RangeInclusive<u8>) -> bool {
        left.contains(&right.start)
            || left.contains(&right.last)
            || right.contains(&left.start)
            || right.contains(&left.last)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"2-4,6-8
2-3,4-5
5-7,7-9
2-8,3-7
6-6,4-6
2-6,4-8";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 2);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 4);
        }
    }
}
