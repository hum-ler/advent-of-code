use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{cmp::Ordering, ops::RangeInclusive};

    use anyhow::{Result, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let (fresh_ranges, ingredients) = parse_input_into_fresh_ranges_and_ingredients(input)?;

        Ok(ingredients
            .into_iter()
            .filter(|ingredient| fresh_ranges.iter().any(|range| range.contains(ingredient)))
            .count())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let (fresh_ranges, _) = parse_input_into_fresh_ranges_and_ingredients(input)?;

        let reduced_ranges = fresh_ranges
            .into_iter()
            .try_fold(Vec::new(), insert_range)?;

        Ok(reduced_ranges.into_iter().map(RangeInclusive::count).sum())
    }

    fn parse_input_into_fresh_ranges_and_ingredients(
        input: &str,
    ) -> Result<(Vec<RangeInclusive<u64>>, Vec<u64>)> {
        let Some((fresh_ranges, ingredients)) = input.split_once("\n\n") else {
            bail!(
                "Cannot split input into fresh ranges and ingredients: {}",
                input
            );
        };

        let fresh_ranges = fresh_ranges
            .lines()
            .map(|line| {
                let Some((start, end)) = line.split_once('-') else {
                    bail!("Cannot split input into start and end: {}", line);
                };

                let start = start.parse()?;
                let end = end.parse()?;

                Ok(start..=end)
            })
            .collect::<Result<Vec<_>>>()?;

        let ingredients = ingredients
            .lines()
            .map(str::parse)
            .collect::<Result<Vec<_>, _>>()?;

        Ok((fresh_ranges, ingredients))
    }

    /// Checks whether the 2 given ranges can be merged into a single range.
    fn is_mergeable(range: &RangeInclusive<u64>, other: &RangeInclusive<u64>) -> bool {
        !(*range.start() > *other.end() + 1 || *other.start() > *range.end() + 1)
    }

    /// Merges the 2 given ranges into a single range.
    ///
    /// Returns None if the 2 ranges are not mergeable.
    fn merge(
        range: &RangeInclusive<u64>,
        other: &RangeInclusive<u64>,
    ) -> Option<RangeInclusive<u64>> {
        is_mergeable(range, other).then(|| {
            match (
                range.start().cmp(other.start()),
                range.end().cmp(other.end()),
            ) {
                // <-- range -->       | <-- range -->
                //       <-- other --> |              <-- other -->
                (Ordering::Less, Ordering::Less) => *range.start()..=*other.end(),

                //       <-- range --> |              <-- range -->
                // <-- other -->       | <-- other -->
                (Ordering::Greater, Ordering::Greater) => *other.start()..=*range.end(),

                // <----- range -----> | <-- range -----> | <---- range --> | <-- range -->
                //    <-- other -->    | <-- other -->    |   <-- other --> | <-- other -->
                (Ordering::Less, Ordering::Equal)
                | (Ordering::Equal, Ordering::Greater)
                | (Ordering::Less, Ordering::Greater)
                | (Ordering::Equal, Ordering::Equal) => range.clone(),

                //    <-- range -->    | <-- range -->    |   <-- range -->
                // <----- other -----> | <-- other -----> | <---- other -->
                (Ordering::Equal, Ordering::Less)
                | (Ordering::Greater, Ordering::Less)
                | (Ordering::Greater, Ordering::Equal) => other.clone(),
            }
        })
    }

    /// Adds a range into the given vec, merging the ranges where applicable.
    fn insert_range(
        ranges: Vec<RangeInclusive<u64>>,
        range_to_insert: RangeInclusive<u64>,
    ) -> Result<Vec<RangeInclusive<u64>>> {
        // Extract all the ranges that can be merged.
        let (mergeable_ranges, mut ranges): (Vec<_>, Vec<_>) = ranges
            .into_iter()
            .partition(|range| is_mergeable(range, &range_to_insert));

        // Reduce all the mergeable ones to a single range.
        let Some(range_to_insert) = mergeable_ranges
            .into_iter()
            .try_fold(range_to_insert, |acc, range| merge(&acc, &range))
        else {
            bail!("Cannot reduce mergeable ranges to a single range");
        };

        // Re-combine.
        ranges.push(range_to_insert);

        Ok(ranges)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"3-5
10-14
16-20
12-18

1
5
8
11
17
32";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 3);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 14);
        }

        #[test]
        fn test_2_a() {
            assert!(is_mergeable(&(2..=3), &(4..=5)));
            assert!(is_mergeable(&(4..=5), &(2..=3)));
            assert!(is_mergeable(&(2..=4), &(3..=5)));
            assert!(is_mergeable(&(3..=5), &(2..=4)));
            assert!(is_mergeable(&(2..=5), &(3..=4)));
            assert!(is_mergeable(&(3..=4), &(2..=5)));
            assert!(!is_mergeable(&(1..=2), &(5..=6)));
            assert!(!is_mergeable(&(5..=6), &(1..=2)));
        }

        #[test]
        fn test_2_b() {
            assert_eq!(merge(&(2..=3), &(4..=5)).unwrap(), 2..=5);
            assert_eq!(merge(&(4..=5), &(2..=3)).unwrap(), 2..=5);
            assert_eq!(merge(&(2..=4), &(3..=5)).unwrap(), 2..=5);
            assert_eq!(merge(&(3..=5), &(2..=4)).unwrap(), 2..=5);
            assert_eq!(merge(&(2..=5), &(3..=4)).unwrap(), 2..=5);
            assert_eq!(merge(&(3..=4), &(2..=5)).unwrap(), 2..=5);
            assert!(merge(&(1..=2), &(5..=6)).is_none());
            assert!(merge(&(5..=6), &(1..=2)).is_none());
        }
    }
}
