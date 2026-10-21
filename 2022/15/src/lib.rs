use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{cmp::Ordering, collections::HashSet, range::RangeInclusive};

    use anyhow::{Context, Result, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        // Consider this manhattan distance of 6 between S and B:
        //     ↑      x_s
        //     +--------------→
        // y_s | ######S######
        //     |  #    #    #
        //     |   #   ####B
        //     |    #  #  #
        // y_t |     xxxxx
        //     |      # #
        //     |       #
        //
        // The distance d from S to the bottom (in fact, any corner) of the diamond is 6.
        //
        // The blackout zone along y = y_t is between x_s ± (d - (y_t - y_s)), if d >= |y_t - y_s|.

        non_beacon_positions(input, 2000000)
    }

    pub(super) fn part_2(input: &str) -> Result<i64> {
        distress_beacon(input, 4000000)
    }

    /// (x, y)
    type Pos = (i64, i64);

    struct Pair {
        sensor: Pos,
        beacon: Pos,
    }

    impl std::str::FromStr for Pair {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((sensor, beacon)) = s
                .strip_prefix("Sensor at x=")
                .and_then(|s| s.split_once(": closest beacon is at x="))
            else {
                bail!("Cannot split input into sensor and beacon: {}", s);
            };

            let Some((x, y)) = sensor.split_once(", y=") else {
                bail!("Cannot split input into sensor x and y: {}", sensor);
            };

            let x = x.parse()?;
            let y = y.parse()?;
            let sensor = (x, y);

            let Some((x, y)) = beacon.split_once(", y=") else {
                bail!("Cannot split input in beacon x and y: {}", beacon);
            };

            let x = x.parse()?;
            let y = y.parse()?;
            let beacon = (x, y);

            Ok(Self { sensor, beacon })
        }
    }

    /// Counts the positions along y that cannot be a beacon.
    fn non_beacon_positions(input: &str, y: i64) -> Result<usize> {
        let pairs = input
            .lines()
            .map(str::parse::<Pair>)
            .collect::<Result<Vec<_>>>()?;

        let non_beacon_ranges = non_beacon_ranges(&pairs, y);

        let physical_beacons_within_ranges = pairs
            .iter()
            .filter(|&pair| pair.beacon.1 == y)
            .filter_map(|pair| {
                non_beacon_ranges
                    .iter()
                    .any(|range| range.contains(&pair.beacon.0))
                    .then_some(pair.beacon.0)
            })
            .collect::<HashSet<_>>();

        (non_beacon_ranges
            .into_iter()
            .map(|range| range.last.abs_diff(range.start) + 1)
            .sum::<u64>() as usize)
            .checked_sub(physical_beacons_within_ranges.len())
            .context("Cannot calculate total positions")
    }

    /// Finds all the ranges along y that are covered by the sensor-beacon blackout diamonds.
    ///
    /// Does not take into consideration the beacons that are located along y.
    fn non_beacon_ranges(pairs: &[Pair], y: i64) -> Vec<RangeInclusive<i64>> {
        let non_beacon_ranges = pairs
            .iter()
            .flat_map(|pair| diamond_positions(pair, y))
            .collect::<Vec<_>>();

        reduce_ranges(non_beacon_ranges)
    }

    /// Finds the range along y that is covered by the sensor-beacon blackout diamond.
    ///
    /// Returns the entire range, even if the beacon itself is within the range.
    fn diamond_positions(pair: &Pair, y: i64) -> Option<RangeInclusive<i64>> {
        let distance = manhatten_distance(pair.beacon, pair.sensor);

        let y_diff = y.abs_diff(pair.sensor.1);

        match distance.cmp(&y_diff) {
            Ordering::Less => None,
            Ordering::Equal => Some((pair.sensor.0..=pair.sensor.0).into()),
            Ordering::Greater => {
                let ext = (distance - y_diff) as i64;

                Some(((pair.sensor.0 - ext)..=(pair.sensor.0 + ext)).into())
            }
        }
    }

    fn manhatten_distance(pos: Pos, other: Pos) -> u64 {
        pos.0.abs_diff(other.0) + pos.1.abs_diff(other.1)
    }

    /// Merges the given ranges into its minimal representation.
    ///
    /// Output ranges are sorted by [RangeInclusive::start].
    fn reduce_ranges(mut ranges: Vec<RangeInclusive<i64>>) -> Vec<RangeInclusive<i64>> {
        ranges.sort_unstable_by_key(|range| range.start);

        let mut reduced = Vec::new();

        for next_range in ranges {
            if reduced.is_empty() {
                reduced.push(next_range);
            }

            if let Some(prev_range) = reduced.pop() {
                if prev_range.last + 1 >= next_range.start {
                    reduced.push(
                        (prev_range.start..=std::cmp::max(prev_range.last, next_range.last)).into(),
                    );
                } else {
                    reduced.push(prev_range);
                    reduced.push(next_range);
                }
            }
        }

        reduced
    }

    /// Finds the distress beacon within the search range.
    ///
    /// Returns the tuning frequency of the distress beacon.
    fn distress_beacon(input: &str, search_range: u64) -> Result<i64> {
        let pairs = input
            .lines()
            .map(str::parse::<Pair>)
            .collect::<Result<Vec<_>>>()?;

        (0..=search_range as i64)
            .find_map(|y| {
                let non_beacon_ranges = non_beacon_ranges(&pairs, y);

                find_distress_beacon(non_beacon_ranges, search_range).map(|x| x * 4000000 + y)
            })
            .context("Cannot locate pos of distress beacon")
    }

    /// Finds the x-coord of the distress beacon, within the search range but outside of any given
    /// non-beacon range.
    fn find_distress_beacon(
        non_beacon_ranges: Vec<RangeInclusive<i64>>,
        search_range: u64,
    ) -> Option<i64> {
        // Because the ranges have been reduced before this, there must be one range that swallows
        // up the entire 0..=search_range, or it cuts off right before the singular beacon location.
        for range in non_beacon_ranges {
            if !range.contains(&0) {
                continue;
            }

            if range.contains(&(search_range as i64)) {
                return None;
            }

            return Some(range.last + 1);
        }

        // If no such range is applicable, the beacon is probably at pos 0.
        Some(0)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"Sensor at x=2, y=18: closest beacon is at x=-2, y=15
Sensor at x=9, y=16: closest beacon is at x=10, y=16
Sensor at x=13, y=2: closest beacon is at x=15, y=3
Sensor at x=12, y=14: closest beacon is at x=10, y=16
Sensor at x=10, y=20: closest beacon is at x=10, y=16
Sensor at x=14, y=17: closest beacon is at x=10, y=16
Sensor at x=8, y=7: closest beacon is at x=2, y=10
Sensor at x=2, y=0: closest beacon is at x=2, y=10
Sensor at x=0, y=11: closest beacon is at x=2, y=10
Sensor at x=20, y=14: closest beacon is at x=25, y=17
Sensor at x=17, y=20: closest beacon is at x=21, y=22
Sensor at x=16, y=7: closest beacon is at x=15, y=3
Sensor at x=14, y=3: closest beacon is at x=15, y=3
Sensor at x=20, y=1: closest beacon is at x=15, y=3";

        #[test]
        fn example_1() {
            assert_eq!(non_beacon_positions(INPUT, 10).unwrap(), 26);
        }

        #[test]
        fn example_2() {
            assert_eq!(distress_beacon(INPUT, 20).unwrap(), 56000011);
        }
    }
}
