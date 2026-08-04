use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{cmp::Ordering, range::Range, str::FromStr};

    use anyhow::{Context, Result, bail};

    pub(super) fn part_1(input: &str) -> Result<u64> {
        let almanac = input.parse::<Almanac>()?;

        almanac
            .location_nums()
            .into_iter()
            .min()
            .context("Cannot find lowest location num")
    }

    pub(super) fn part_2(input: &str) -> Result<u64> {
        let almanac = input.parse::<Almanac>()?;

        almanac
            .seeds
            .chunks(2)
            .flat_map(|chunk| {
                let mut ranges = vec![(chunk[0]..chunk[0] + chunk[1]).into()];

                for mapper in &almanac.mappers {
                    ranges = mapper.map_ranges(&ranges);
                }

                ranges
            })
            .map(|range| range.start)
            .min()
            .context("Cannot find lowest location num")
    }

    struct Map {
        src_range: Range<u64>,
        dst_range: Range<u64>,
    }

    impl FromStr for Map {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let values = s
                .split_whitespace()
                .map(str::parse)
                .collect::<Result<Vec<_>, _>>()?;
            if values.len() != 3 {
                bail!("Invalid map: {}", s);
            }

            Ok(Self {
                src_range: (values[1]..values[1] + values[2]).into(),
                dst_range: (values[0]..values[0] + values[2]).into(),
            })
        }
    }

    impl Map {
        fn map(&self, src: u64) -> Option<u64> {
            self.src_range
                .contains(&src)
                .then(|| self.dst_range.start + src.abs_diff(self.src_range.start))
        }

        /// Maps the given Range.
        ///
        /// (mapped, remainder)
        fn map_range(&self, range: Range<u64>) -> (Vec<Range<u64>>, Vec<Range<u64>>) {
            match (
                range.start.cmp(&self.src_range.start),
                range.end.cmp(&self.src_range.end),
            ) {
                // <-- range -->
                //     <-- src_range -->
                (Ordering::Less, Ordering::Less) if range.end > self.src_range.start => {
                    let len = range.end.abs_diff(self.src_range.start);

                    (
                        vec![(self.dst_range.start..self.dst_range.start + len).into()],
                        vec![(range.start..self.src_range.start).into()],
                    )
                }

                // <--     range     -->
                //     <-- src_range -->
                (Ordering::Less, Ordering::Equal) => (
                    vec![self.dst_range],
                    vec![(range.start..self.src_range.start).into()],
                ),

                // <--     range     -->
                //   <-- src_range -->
                (Ordering::Less, Ordering::Greater) => (
                    vec![self.dst_range],
                    vec![
                        (range.start..self.src_range.start).into(),
                        (self.src_range.end..range.end).into(),
                    ],
                ),

                // <-- range -->
                // <--   src_range   -->
                (Ordering::Equal, Ordering::Less) => {
                    let len = range.end.abs_diff(range.start);

                    (
                        vec![(self.dst_range.start..self.dst_range.start + len).into()],
                        Vec::new(),
                    )
                }

                // <--   range   -->
                // <-- src_range -->
                (Ordering::Equal, Ordering::Equal) => (vec![self.dst_range], Vec::new()),

                // <--     range     -->
                // <-- src_range -->
                (Ordering::Equal, Ordering::Greater) => (
                    vec![self.dst_range],
                    vec![(self.src_range.end..range.end).into()],
                ),

                //     <-- range -->
                // <--   src_range   -->
                (Ordering::Greater, Ordering::Less) => {
                    let offset = range.start.abs_diff(self.src_range.start);
                    let len = range.end.abs_diff(range.start);

                    (
                        vec![
                            (self.dst_range.start + offset..self.dst_range.start + offset + len)
                                .into(),
                        ],
                        Vec::new(),
                    )
                }

                //         <-- range -->
                // <--   src_range   -->
                (Ordering::Greater, Ordering::Equal) => {
                    let offset = range.start.abs_diff(self.src_range.start);

                    (
                        vec![(self.dst_range.start + offset..self.dst_range.end).into()],
                        Vec::new(),
                    )
                }

                //         <-- range -->
                // <-- src_range -->
                (Ordering::Greater, Ordering::Greater) if range.start < self.src_range.end => {
                    let offset = range.start.abs_diff(self.src_range.start);

                    (
                        vec![(self.dst_range.start + offset..self.dst_range.end).into()],
                        vec![(self.src_range.end..range.end).into()],
                    )
                }
                _ => (Vec::new(), vec![range]),
            }
        }
    }

    struct Mapper {
        maps: Vec<Map>,
    }

    impl FromStr for Mapper {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let maps = s
                .lines()
                .skip(1)
                .map(str::parse)
                .collect::<Result<Vec<_>>>()?;

            Ok(Self { maps })
        }
    }

    impl Mapper {
        fn map(&self, src: u64) -> u64 {
            self.maps.iter().find_map(|map| map.map(src)).unwrap_or(src)
        }

        fn map_ranges(&self, ranges: &[Range<u64>]) -> Vec<Range<u64>> {
            let mut has_been_mapped = Vec::new();
            let mut to_be_mapped = ranges.to_owned();

            for map in &self.maps {
                // Collect remainders to pass to the next Map.
                let mut remainders = Vec::new();

                for range in to_be_mapped {
                    let (mapped, remainder) = map.map_range(range);

                    has_been_mapped.extend(mapped);
                    remainders.extend(remainder);
                }

                to_be_mapped = remainders;
            }

            has_been_mapped.extend(to_be_mapped);

            has_been_mapped
        }
    }

    struct Almanac {
        seeds: Vec<u64>,
        mappers: Vec<Mapper>,
    }

    impl FromStr for Almanac {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((seeds, mappers)) =
                s.strip_prefix("seeds: ").and_then(|s| s.split_once("\n\n"))
            else {
                bail!("Cannot split input into seeds and mappers: {}", s);
            };

            let seeds = seeds
                .split_whitespace()
                .map(str::parse)
                .collect::<Result<Vec<_>, _>>()?;

            let mappers = mappers
                .split_terminator("\n\n")
                .map(str::parse)
                .collect::<Result<Vec<_>>>()?;

            Ok(Self { seeds, mappers })
        }
    }

    impl Almanac {
        fn location_nums(&self) -> Vec<u64> {
            self.seeds
                .iter()
                .map(|seed| {
                    self.mappers
                        .iter()
                        .fold(*seed, |acc, mapper| mapper.map(acc))
                })
                .collect()
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "seeds: 79 14 55 13

seed-to-soil map:
50 98 2
52 50 48

soil-to-fertilizer map:
0 15 37
37 52 2
39 0 15

fertilizer-to-water map:
49 53 8
0 11 42
42 0 7
57 7 4

water-to-light map:
88 18 7
18 25 70

light-to-temperature map:
45 77 23
81 45 19
68 64 13

temperature-to-humidity map:
0 69 1
1 0 69

humidity-to-location map:
60 56 37
56 93 4";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 35);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 46);
        }
    }
}
