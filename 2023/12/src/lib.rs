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

    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let records = input
            .lines()
            .map(str::parse::<Record>)
            .collect::<Result<Vec<_>>>()?;

        let mut cache = Default::default();

        Ok(records
            .iter()
            .map(|record| record.count_arrangements(&mut cache))
            .sum())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let records = input
            .lines()
            .map(str::parse::<Record>)
            .collect::<Result<Vec<_>>>()?;

        let records = records.into_iter().map(Record::unfold).collect::<Vec<_>>();

        let mut cache = Default::default();

        Ok(records
            .iter()
            .map(|record| record.count_arrangements(&mut cache))
            .sum())
    }

    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
    enum Spring {
        Unknown,
        Operational,
        Damaged,
    }

    impl TryFrom<char> for Spring {
        type Error = anyhow::Error;

        fn try_from(value: char) -> std::result::Result<Self, Self::Error> {
            match value {
                '?' => Ok(Self::Unknown),
                '.' => Ok(Self::Operational),
                '#' => Ok(Self::Damaged),
                _ => Err(anyhow!("Invalid spring: {}", value)),
            }
        }
    }

    #[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
    struct Record {
        springs: Vec<Spring>,
        groups: Vec<usize>,
    }

    impl std::str::FromStr for Record {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((springs, groups)) = s.split_once(' ') else {
                bail!("Cannot split input into springs and groups: {}", s);
            };

            let springs = springs
                .chars()
                .map(char::try_into)
                .collect::<Result<Vec<_>>>()?;

            let groups = groups
                .split_terminator(',')
                .map(str::parse)
                .collect::<Result<Vec<_>, _>>()?;

            Ok(Self { springs, groups })
        }
    }

    impl Record {
        fn count_arrangements(&self, cache: &mut HashMap<Record, usize>) -> usize {
            Self::count_arrangements_helper(self.clone(), cache)
        }

        fn count_arrangements_helper(record: Record, cache: &mut HashMap<Record, usize>) -> usize {
            let record = record.trim_start();

            if let Some(cached) = cache.get(&record) {
                return *cached;
            }

            let Some(record) = Self::consume_first_group(record.clone()) else {
                return *cache.entry(record).or_insert(0);
            };

            // No more groups but there are actual damaged springs remaining.
            if record.groups.is_empty() && record.springs.contains(&Spring::Damaged) {
                return *cache.entry(record).or_insert(0);
            }

            // No more springs but there are actual groups remaining.
            if record.springs.is_empty() && !record.groups.is_empty() {
                return *cache.entry(record).or_insert(0);
            }

            let Some(first_unknown) = record
                .springs
                .iter()
                .position(|spring| matches!(spring, Spring::Unknown))
            else {
                // No more unknown springs, so an exact match is required.

                let arrangement = record.is_exact_match() as usize;

                return *cache.entry(record).or_insert(arrangement);
            };

            let arrangements = [Spring::Damaged, Spring::Operational]
                .into_iter()
                .map(|replacement| {
                    let mut record = record.clone();
                    record.springs[first_unknown] = replacement;

                    Self::count_arrangements_helper(record, cache)
                })
                .sum();

            *cache.entry(record).or_insert(arrangements)
        }

        /// Trims all [Spring::Operational]s from the start of [Record::springs].
        fn trim_start(mut self) -> Self {
            if let Some(pos) = self
                .springs
                .iter()
                .position(|spring| matches!(spring, Spring::Unknown | Spring::Damaged))
            {
                self.springs = self.springs[pos..].to_vec();
            }

            self
        }

        /// Trims all [Spring::Operational]s from the end of [Record::springs].
        #[allow(dead_code)]
        fn trim_end(mut self) -> Self {
            if let Some(pos) = self
                .springs
                .iter()
                .rposition(|spring| matches!(spring, Spring::Unknown | Spring::Damaged))
            {
                self.springs = self.springs[..=pos].to_vec();
            }

            self
        }

        /// Checks whether [Record::springs] is an exact match of [Record::groups].
        ///
        /// Note that [Record::springs] must contain only [Spring::Operational]s and
        /// [Spring::Damaged]s for the check to be meaningful.
        fn is_exact_match(&self) -> bool {
            if self.springs.contains(&Spring::Unknown) {
                return false;
            }

            let counts = self
                .springs
                .split(|spring| matches!(spring, Spring::Operational))
                .filter(|slice| !slice.is_empty())
                .map(|slice| slice.len())
                .collect::<Vec<_>>();

            counts == self.groups
        }

        /// Removes the first group (from [Record::groups]) and the corresponding [Spring]s (from
        /// [Record::springs]), if applicable.
        ///
        /// For example, `###.??? 3,1,1` becomes `??? 1,1`. Note that the function also removes the
        /// [Spring::Operational] behind the 3 removed [Spring::Damaged].
        ///
        /// If the trailing [Spring::Operational] is not available (e.g. `### 3`) then nothing is
        /// removed. Use [Record::is_exact_match] to check for this case.
        ///
        /// Returns None if the first group cannot possibly match up with the actual [Spring]s. For
        /// example, `##.??? 3,1,1`.
        fn consume_first_group(mut record: Self) -> Option<Self> {
            let consecutive_damaged = record
                .springs
                .iter()
                .take_while(|spring| matches!(spring, Spring::Damaged))
                .count();

            if consecutive_damaged > 0
                && let Some(Spring::Operational) = record.springs.get(consecutive_damaged)
                && let Some(first) = record.groups.first()
            {
                if consecutive_damaged != *first {
                    return None;
                }

                record.springs = record
                    .springs
                    .iter()
                    .skip(consecutive_damaged + 1)
                    .cloned()
                    .collect();
                record.groups.remove(0);
            }

            Some(record)
        }

        /// Removes the last group (from [Record::groups]) and the corresponding [Spring]s (from
        /// [Record::springs]), if applicable.
        ///
        /// For example, `???.### 1,1,3` becomes `??? 1,1`. Note that the function also removes the
        /// [Spring::Operational] in front of the 3 removed [Spring::Damaged].
        ///
        /// If the preceding [Spring::Operational] is not available (e.g. `### 3`) then nothing is
        /// removed. Use [Record::is_exact_match] to check for this case.
        ///
        /// Returns None if the last group cannot possibly match up with the actual [Spring]s. For
        /// example, `???.## 1,1,3`.
        #[allow(dead_code)]
        fn consume_last_group(mut record: Self) -> Option<Self> {
            let consecutive_damaged = record
                .springs
                .iter()
                .rev()
                .take_while(|spring| matches!(spring, Spring::Damaged))
                .count();

            if consecutive_damaged > 0
                && consecutive_damaged < record.springs.len()
                && let Some(Spring::Operational) = record
                    .springs
                    .get(record.springs.len() - consecutive_damaged)
                && let Some(last) = record.groups.last()
            {
                if consecutive_damaged != *last {
                    return None;
                }

                record.springs = record
                    .springs
                    .iter()
                    .take(record.springs.len() - consecutive_damaged)
                    .cloned()
                    .collect();
                record.groups.pop();
            }

            Some(record)
        }

        /// Unfolds the [Record] to become 5 times as large.
        fn unfold(mut self) -> Self {
            self.springs.push(Spring::Unknown);
            self.springs = self.springs.repeat(5);
            self.springs.pop();

            self.groups = self.groups.repeat(5);

            self
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "???.### 1,1,3
.??..??...?##. 1,1,3
?#?#?#?#?#?#?#? 1,3,1,6
????.#...#... 4,1,1
????.######..#####. 1,6,5
?###???????? 3,2,1";

        #[test]
        fn test_1_a() {
            assert_eq!(
                Record {
                    springs: vec![Spring::Operational, Spring::Operational, Spring::Damaged],
                    ..Default::default()
                }
                .trim_start(),
                Record {
                    springs: vec![Spring::Damaged],
                    ..Default::default()
                }
            );

            assert_eq!(
                Record {
                    springs: vec![Spring::Operational, Spring::Damaged],
                    ..Default::default()
                }
                .trim_start(),
                Record {
                    springs: vec![Spring::Damaged],
                    ..Default::default()
                }
            );

            assert_eq!(
                Record {
                    springs: vec![Spring::Damaged],
                    ..Default::default()
                }
                .trim_start(),
                Record {
                    springs: vec![Spring::Damaged],
                    ..Default::default()
                }
            );

            assert_eq!(Record::default().trim_start(), Default::default());
        }

        #[test]
        fn test_1_b() {
            assert_eq!(
                Record {
                    springs: vec![Spring::Damaged, Spring::Operational, Spring::Operational,],
                    ..Default::default()
                }
                .trim_end(),
                Record {
                    springs: vec![Spring::Damaged],
                    ..Default::default()
                }
            );

            assert_eq!(
                Record {
                    springs: vec![Spring::Damaged, Spring::Operational],
                    ..Default::default()
                }
                .trim_end(),
                Record {
                    springs: vec![Spring::Damaged],
                    ..Default::default()
                }
            );

            assert_eq!(
                Record {
                    springs: vec![Spring::Damaged],
                    ..Default::default()
                }
                .trim_end(),
                Record {
                    springs: vec![Spring::Damaged],
                    ..Default::default()
                }
            );

            assert_eq!(Record::default().trim_end(), Default::default());
        }

        #[test]
        fn test_1_c() {
            assert!(
                Record {
                    springs: vec![
                        Spring::Damaged,
                        Spring::Operational,
                        Spring::Damaged,
                        Spring::Damaged,
                        Spring::Operational,
                        Spring::Operational,
                        Spring::Damaged,
                        Spring::Damaged,
                        Spring::Damaged,
                    ],
                    groups: vec![1, 2, 3]
                }
                .is_exact_match()
            );

            assert!(
                Record {
                    springs: vec![
                        Spring::Operational,
                        Spring::Damaged,
                        Spring::Operational,
                        Spring::Damaged,
                        Spring::Damaged,
                        Spring::Operational,
                        Spring::Operational,
                        Spring::Damaged,
                        Spring::Damaged,
                        Spring::Damaged,
                        Spring::Operational,
                        Spring::Operational,
                    ],
                    groups: vec![1, 2, 3]
                }
                .is_exact_match()
            );

            assert!(Record::default().is_exact_match());

            assert!(
                Record {
                    springs: vec![Spring::Operational],
                    ..Default::default()
                }
                .is_exact_match()
            );

            assert!(
                Record {
                    springs: vec![Spring::Damaged],
                    groups: vec![1]
                }
                .is_exact_match()
            );
        }

        #[test]
        fn test_2() {
            assert_eq!(
                Record {
                    springs: vec![Spring::Operational, Spring::Damaged],
                    groups: vec![1]
                }
                .unfold(),
                Record {
                    springs: vec![
                        Spring::Operational,
                        Spring::Damaged,
                        Spring::Unknown,
                        Spring::Operational,
                        Spring::Damaged,
                        Spring::Unknown,
                        Spring::Operational,
                        Spring::Damaged,
                        Spring::Unknown,
                        Spring::Operational,
                        Spring::Damaged,
                        Spring::Unknown,
                        Spring::Operational,
                        Spring::Damaged,
                    ],
                    groups: vec![1, 1, 1, 1, 1]
                }
            );
        }

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 21);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 525152);
        }
    }
}
