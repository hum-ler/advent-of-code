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

    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let blacklist = input
            .lines()
            .map(|line| {
                let Some((start, last)) = line.split_once('-') else {
                    bail!("Cannot split input into start and last: {}", line);
                };

                let start = start.parse::<u32>()?;
                let last = last.parse::<u32>()?;

                Ok((start..=last).into())
            })
            .collect::<Result<Vec<_>>>()?;

        first_allowed_ip((u32::MIN..=u32::MAX).into(), &blacklist)
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let blacklist = input
            .lines()
            .map(|line| {
                let Some((start, last)) = line.split_once('-') else {
                    bail!("Cannot split input into start and last: {}", line);
                };

                let start = start.parse::<u32>()?;
                let last = last.parse::<u32>()?;

                Ok((start..=last).into())
            })
            .collect::<Result<Vec<_>>>()?;

        Ok(allowed_ips((u32::MIN..=u32::MAX).into(), &blacklist))
    }

    /// Filters the given full range of values by the blacklist.
    ///
    /// Resultant ranges will be arranged from smallest to largest start value.
    fn filter_ranges(
        full_range: RangeInclusive<u32>,
        blacklist: &[RangeInclusive<u32>],
    ) -> Vec<RangeInclusive<u32>> {
        blacklist
            .iter()
            .fold(vec![full_range], |acc, blacklist_range| {
                acc.into_iter()
                    .flat_map(|input_range| range_sub(input_range, blacklist_range))
                    .collect()
            })
    }

    /// Substracts one range by another.
    ///
    /// Resultant ranges will be arranged from smallest to largest start value.
    fn range_sub(from: RangeInclusive<u32>, by: &RangeInclusive<u32>) -> Vec<RangeInclusive<u32>> {
        match (by.contains(&from.start), by.contains(&from.last)) {
            // <----- by ----->
            //   <-- from -->
            (true, true) => Vec::new(),

            // <--- by --->
            //     <-- from -->
            (true, false) => vec![(by.last + 1..=from.last).into()],

            //     <--- by --->
            // <-- from -->
            (false, true) => vec![(from.start..=by.start - 1).into()],

            //   <--- by --->
            // <---- from ---->
            (false, false) if from.contains(&by.start) => {
                let mut fragments = Vec::new();

                // Check for boundary.
                if from.start < by.start {
                    fragments.push((from.start..=by.start - 1).into());
                }
                if from.last > by.last {
                    fragments.push((by.last + 1..=from.last).into());
                }

                fragments
            }

            // <--- by ---> <-- form -->
            (false, false) => vec![from],
        }
    }

    /// Finds the first IP allowed through the firewall.
    fn first_allowed_ip(
        full_range: RangeInclusive<u32>,
        blacklist: &[RangeInclusive<u32>],
    ) -> Result<u32> {
        filter_ranges(full_range, blacklist)
            .first()
            .map(|range| range.start)
            .ok_or(anyhow!("Cannot find first allowed IP"))
    }

    /// Counts the number of IPs allowed through the firewall.
    fn allowed_ips(full_range: RangeInclusive<u32>, blacklist: &[RangeInclusive<u32>]) -> u32 {
        filter_ranges(full_range, blacklist)
            .into_iter()
            .map(|range| range.last - range.start + 1)
            .sum()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(
                first_allowed_ip(
                    (0..=9).into(),
                    &[(5..=8).into(), (0..=2).into(), (4..=7).into()]
                )
                .unwrap(),
                3
            );
        }

        #[test]
        fn test_1() {
            assert_eq!(range_sub((2..=4).into(), &(1..=5).into()), []);
            assert_eq!(range_sub((2..=4).into(), &(2..=5).into()), []);
            assert_eq!(range_sub((2..=4).into(), &(1..=4).into()), []);
            assert_eq!(range_sub((2..=4).into(), &(2..=4).into()), []);
            assert_eq!(range_sub((2..=2).into(), &(2..=4).into()), []);
            assert_eq!(range_sub((4..=4).into(), &(2..=4).into()), []);
            assert_eq!(range_sub((2..=4).into(), &(1..=3).into()), [(4..=4).into()]);
            assert_eq!(range_sub((2..=4).into(), &(2..=3).into()), [(4..=4).into()]);
            assert_eq!(range_sub((2..=4).into(), &(3..=5).into()), [(2..=2).into()]);
            assert_eq!(range_sub((2..=4).into(), &(3..=4).into()), [(2..=2).into()]);
            assert_eq!(
                range_sub((2..=4).into(), &(3..=3).into()),
                [(2..=2).into(), (4..=4).into()]
            );
            assert_eq!(range_sub((2..=3).into(), &(3..=3).into()), [(2..=2).into()]);
            assert_eq!(range_sub((3..=4).into(), &(3..=3).into()), [(4..=4).into()]);
            assert_eq!(range_sub((2..=3).into(), &(4..=5).into()), [(2..=3).into()]);
            assert_eq!(range_sub((3..=4).into(), &(1..=2).into()), [(3..=4).into()]);
        }

        #[test]
        fn example_2() {
            assert_eq!(
                allowed_ips(
                    (0..=9).into(),
                    &[(5..=8).into(), (0..=2).into(), (4..=7).into()]
                ),
                2
            );
        }
    }
}
