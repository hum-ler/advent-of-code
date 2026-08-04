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
        let mut platform = input.parse::<Platform>()?;

        platform.tilt_north();

        Ok(platform.total_load())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        // Find a cyclically recurring pattern.

        let mut platform = input.parse::<Platform>()?;

        // {pattern_hash => cycle}
        let mut history: HashMap<usize, usize> = Default::default();
        let mut remaining_cycles = 0;

        for cycle in 0..1000000000 {
            platform.cycle();

            let hash = platform.hash();

            if let Some(prev_cycle) = history.get(&hash) {
                let period = cycle - prev_cycle;

                remaining_cycles = (999999999 - cycle) % period;

                break;
            }

            history.entry(hash).or_insert(cycle);
        }

        for _ in 0..remaining_cycles {
            platform.cycle();
        }

        Ok(platform.total_load())
    }

    enum Rock {
        Rounded,
        Cube,
        None,
    }

    struct Platform {
        rocks: Vec<Vec<Rock>>,
        size: usize,
    }

    impl std::str::FromStr for Platform {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let rocks = s
                .lines()
                .map(|line| {
                    line.chars()
                        .map(|ch| match ch {
                            'O' => Ok(Rock::Rounded),
                            '#' => Ok(Rock::Cube),
                            '.' => Ok(Rock::None),
                            _ => Err(anyhow!("Invalid rock: {}", ch)),
                        })
                        .collect::<Result<Vec<_>>>()
                })
                .collect::<Result<Vec<_>>>()?;
            if rocks.is_empty() {
                bail!("Input is empty");
            }

            let size = rocks.len();

            if !rocks.iter().all(|row| row.len() == size) {
                bail!("Input is not a square");
            }

            Ok(Self { rocks, size })
        }
    }

    impl Platform {
        fn total_load(&self) -> usize {
            self.rocks
                .iter()
                .enumerate()
                .map(|(row, rocks)| {
                    let unit_load = self.size - row;

                    rocks
                        .iter()
                        .filter(|rock| matches!(rock, Rock::Rounded))
                        .count()
                        * unit_load
                })
                .sum()
        }

        fn cycle(&mut self) {
            self.tilt_north();
            self.tilt_west();
            self.tilt_south();
            self.tilt_east();
        }

        /// Tilts [Platform] to the north.
        ///
        /// See [Platform::tilt_west] for explanation.
        fn tilt_north(&mut self) {
            for col in 0..self.size {
                let mut avail_pos = 0;

                for row in 0..self.size {
                    match self.rocks[row][col] {
                        Rock::Rounded => {
                            if avail_pos < row {
                                self.rocks[avail_pos][col] = Rock::Rounded;
                                self.rocks[row][col] = Rock::None;
                            }

                            avail_pos += 1;
                        }
                        Rock::Cube => avail_pos = row + 1,
                        Rock::None => {}
                    }
                }
            }
        }

        /// Tilts [Platform] to the east.
        ///
        /// See [Platform::tilt_west] for explanation.
        fn tilt_east(&mut self) {
            for row in 0..self.size {
                let mut avail_pos = self.size - 1;

                for col in (0..self.size).rev() {
                    match self.rocks[row][col] {
                        Rock::Rounded => {
                            if avail_pos > col {
                                self.rocks[row][avail_pos] = Rock::Rounded;
                                self.rocks[row][col] = Rock::None;
                            }

                            avail_pos = avail_pos.saturating_sub(1);
                        }
                        Rock::Cube => avail_pos = col.saturating_sub(1),
                        Rock::None => {}
                    }
                }
            }
        }

        /// Tilts [Platform] to the south.
        ///
        /// See [Platform::tilt_west] for explanation.
        fn tilt_south(&mut self) {
            for col in 0..self.size {
                let mut avail_pos = self.size - 1;

                for row in (0..self.size).rev() {
                    match self.rocks[row][col] {
                        Rock::Rounded => {
                            if avail_pos > row {
                                self.rocks[avail_pos][col] = Rock::Rounded;
                                self.rocks[row][col] = Rock::None;
                            }

                            avail_pos = avail_pos.saturating_sub(1);
                        }
                        Rock::Cube => avail_pos = row.saturating_sub(1),
                        Rock::None => {}
                    }
                }
            }
        }

        /// Tilts [Platform] to the west.
        fn tilt_west(&mut self) {
            for row in 0..self.size {
                // Keeps track of the next available position that a rounded rock can roll into.
                let mut avail_pos = 0;

                for col in 0..self.size {
                    match self.rocks[row][col] {
                        Rock::Rounded => {
                            // If there is an available position on the left, do the roll.
                            if avail_pos < col {
                                self.rocks[row][avail_pos] = Rock::Rounded;
                                self.rocks[row][col] = Rock::None;
                            }

                            // Next avail_pos is to the right of this rock, either avail_pos + 1
                            // (when there is a roll) or col + 1 (when avail_pos == col).
                            avail_pos += 1;
                        }
                        Rock::Cube => avail_pos = col + 1, // new obstacle
                        Rock::None => {}
                    }
                }
            }
        }

        /// Get a quick hash of the [Rock::Rounded] positions.
        fn hash(&self) -> usize {
            self.rocks
                .iter()
                .enumerate()
                .map(|(row, rocks)| {
                    rocks
                        .iter()
                        .enumerate()
                        .map(|(col, rock)| {
                            if matches!(rock, Rock::Rounded) {
                                (row + 1) * (self.size + 1) + col + 1
                            } else {
                                0
                            }
                        })
                        .sum::<usize>()
                })
                .sum()
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "O....#....
O.OO#....#
.....##...
OO.#O....O
.O.....O#.
O.#..O.#.#
..O..#O..O
.......O..
#....###..
#OO..#....";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 136);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 64);
        }
    }
}
