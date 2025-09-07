use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::str::FromStr;

    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        animate_and_count(input, 100)
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        animate_with_stuck_lights_and_count(input, 100)
    }

    /// A 2-dimensional square grid of lights.
    #[derive(Clone)]
    struct Grid {
        /// The light grid itself, with an additional 1-light border around all 4 sides.
        ///
        /// The border is purely for reducing comparisons when [Grid::animate] is called.
        lights: Vec<Vec<bool>>,

        /// The row / col size of the original input grid (without any border).
        size: usize,
    }

    impl FromStr for Grid {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let orig_lights = s
                .lines()
                .map(|line| {
                    line.chars()
                        .map(|ch| match ch {
                            '.' => Ok(false),
                            '#' => Ok(true),
                            _ => Err(anyhow!("Invalid char: {}", ch)),
                        })
                        .collect::<Result<Vec<_>>>()
                })
                .collect::<Result<Vec<_>>>()?;

            let size = orig_lights.len();
            if !orig_lights.iter().all(|row| row.len() == size) {
                bail!("Invalid input: not a square grid");
            }

            // Create a larger grid of lights (orig_light + 1-light border), and copy orig_lights
            // into the middle of it.
            let mut lights = vec![vec![false; size + 2]; size + 2];
            for row in 1..=size {
                lights[row][1..=size].copy_from_slice(orig_lights[row - 1].as_slice());
            }

            Ok(Self { lights, size })
        }
    }

    impl Grid {
        /// Generates the next [Grid] from a prev one.
        fn animate(self) -> Self {
            let mut new_grid = self.clone();

            for row in 1..=self.size {
                for col in 1..=self.size {
                    new_grid.lights[row][col] = matches!(
                        (self.lights[row][col], self.sum_neighbours(row, col)),
                        (true, 2..=3) | (false, 3)
                    );
                }
            }

            new_grid
        }

        /// Counts the number of lights that are on in the [Grid].
        fn sum(&self) -> usize {
            self.lights.iter().flatten().filter(|&light| *light).count()
        }

        /// Counts the number of lights that are on around the light at (row, col).
        ///
        /// row and col must be >= 1 and <= Grid::size.
        fn sum_neighbours(&self, row: usize, col: usize) -> usize {
            [
                self.lights[row - 1][col],
                self.lights[row - 1][col + 1],
                self.lights[row][col + 1],
                self.lights[row + 1][col + 1],
                self.lights[row + 1][col],
                self.lights[row + 1][col - 1],
                self.lights[row][col - 1],
                self.lights[row - 1][col - 1],
            ]
            .into_iter()
            .filter(|light| *light)
            .count()
        }

        /// Turns the lights at the corners on.
        fn set_stuck_lights(&mut self) {
            if self.size > 0 {
                self.lights[1][1] = true;
                self.lights[1][self.size] = true;
                self.lights[self.size][self.size] = true;
                self.lights[self.size][1] = true;
            }
        }

        /// Generates the next [Grid] from a prev one, skipping the corner lights.
        fn animate_with_stuck_lights(self) -> Self {
            let mut new_grid = self.clone();

            for row in 1..=self.size {
                for col in 1..=self.size {
                    match (row, col) {
                        (1, 1) => continue,
                        (1, size) | (size, 1) if size == self.size => continue,
                        (row, col) if row == self.size && col == self.size => continue,
                        _ => {}
                    }

                    new_grid.lights[row][col] = matches!(
                        (self.lights[row][col], self.sum_neighbours(row, col)),
                        (true, 2..=3) | (false, 3)
                    );
                }
            }

            new_grid
        }
    }

    fn animate_and_count(input: &str, cycles: usize) -> Result<usize> {
        let mut grid = input.parse::<Grid>()?;

        for _ in 0..cycles {
            grid = grid.animate();
        }

        Ok(grid.sum())
    }

    fn animate_with_stuck_lights_and_count(input: &str, cycles: usize) -> Result<usize> {
        let mut grid = input.parse::<Grid>()?;
        grid.set_stuck_lights();

        for _ in 0..cycles {
            grid = grid.animate_with_stuck_lights();
        }

        Ok(grid.sum())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r".#.#.#
...##.
#....#
..#...
#.#..#
####..";

            assert_eq!(animate_and_count(input, 4).unwrap(), 4);
        }

        #[test]
        fn example_2() {
            let input = r".#.#.#
...##.
#....#
..#...
#.#..#
####..";

            assert_eq!(animate_with_stuck_lights_and_count(input, 5).unwrap(), 17);
        }
    }
}
