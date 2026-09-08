use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

mod solution {
    use anyhow::{Result, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let (locks, keys) = parse_input_into_locks_and_keys(input)?;

        Ok(locks
            .iter()
            .map(|lock| keys.iter().filter(|key| fits_into(key, lock)).count())
            .sum())
    }

    type Heights = [u8; 5];

    /// Free space available in each column.
    type Lock = Heights;

    /// Space taken up in each column.
    type Key = Heights;

    fn parse_input_into_locks_and_keys(input: &str) -> Result<(Vec<Lock>, Vec<Key>)> {
        let mut locks = Vec::new();
        let mut keys = Vec::new();

        for schematic in input.split_terminator("\n\n") {
            let lines = schematic.lines().collect::<Vec<_>>();
            if !lines.len() == 7 {
                bail!("Input has incorrect height: {}", schematic);
            }

            if !lines.iter().all(|line| line.chars().count() == 5) {
                bail!("Input has incorrect width: {}", schematic);
            }

            if lines[0] == "#####" {
                let lock =
                    lines
                        .into_iter()
                        .skip(1)
                        .take(5)
                        .fold(Lock::default(), |mut acc, line| {
                            line.char_indices().for_each(|(col, ch)| {
                                if ch == '.' {
                                    acc[col] += 1;
                                }
                            });

                            acc
                        });

                locks.push(lock);
            } else if lines[0] == "....." {
                let key =
                    lines
                        .into_iter()
                        .skip(1)
                        .take(5)
                        .fold(Key::default(), |mut acc, line| {
                            line.char_indices().for_each(|(col, ch)| {
                                if ch == '#' {
                                    acc[col] += 1;
                                }
                            });

                            acc
                        });

                keys.push(key);
            } else {
                bail!("Invalid schematic: {}", schematic);
            }
        }

        Ok((locks, keys))
    }

    fn fits_into(key: &Key, lock: &Lock) -> bool {
        key.iter()
            .zip(lock)
            .all(|(key_col, lock_col)| lock_col.checked_sub(*key_col).is_some())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = "#####
.####
.####
.####
.#.#.
.#...
.....

#####
##.##
.#.##
...##
...#.
...#.
.....

.....
#....
#....
#...#
#.#.#
#.###
#####

.....
.....
#.#..
###..
###.#
###.#
#####

.....
.....
.....
#....
#.#..
#.#.#
#####";

            assert_eq!(part_1(input).unwrap(), 3);
        }
    }
}
