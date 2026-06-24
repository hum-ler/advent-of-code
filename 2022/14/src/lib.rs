use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{cmp::max, collections::HashSet, str::FromStr};

    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let mut cave = input.parse::<Cave>()?;

        let mut total_sand = 0;
        while cave.drop_sand_without_floor().is_some() {
            total_sand += 1;
        }

        Ok(total_sand)
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let mut cave = input.parse::<Cave>()?;

        let mut total_sand = 0;
        while cave.drop_sand_with_floor().is_some() {
            total_sand += 1;
        }

        Ok(total_sand)
    }

    /// (x, y)
    type Pos = (usize, usize);

    struct Cave {
        obstacles: HashSet<Pos>,
        sand_src: Pos,
        max_y: usize,
    }

    impl FromStr for Cave {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let rocks_ends = s
                .lines()
                .map(|line| {
                    line.split_terminator(" -> ")
                        .map(Self::parse_pos)
                        .collect::<Result<Vec<_>, _>>()
                })
                .collect::<Result<Vec<_>>>()?;

            let max_y = rocks_ends
                .iter()
                .flatten()
                .fold(0, |acc, (_, y)| max(acc, *y));

            let obstacles = rocks_ends
                .into_iter()
                .map(|line| {
                    line.windows(2)
                        .map(|window| Self::generate_line(window[0], window[1]))
                        .collect::<Result<Vec<_>>>()
                })
                .collect::<Result<Vec<_>>>()?
                .into_iter()
                .flatten()
                .flatten()
                .collect::<HashSet<_>>();

            Ok(Self {
                obstacles,
                sand_src: (500, 0),
                max_y,
            })
        }
    }

    impl Cave {
        fn parse_pos(input: &str) -> Result<Pos> {
            let Some((x, y)) = input.split_once(',') else {
                bail!("Cannot split input into x and y: {}", input);
            };

            let x = x.parse()?;
            let y = y.parse()?;

            Ok((x, y))
        }

        /// Completes the line from start to end (inclusive).
        ///
        /// The output Vec is *not in order*.
        fn generate_line(start: Pos, end: Pos) -> Result<Vec<Pos>> {
            match (start, end) {
                ((x1, y1), (x2, y2)) if x1 == x2 && y1 == y2 => Ok(vec![start]),
                ((x1, y1), (x2, y2)) if x1 == x2 && y1 != y2 => {
                    let x = x1;
                    let mut positions = vec![start, end];

                    if y1 < y2 {
                        for y in y1 + 1..y2 {
                            positions.push((x, y));
                        }
                    } else {
                        for y in y2 + 1..y1 {
                            positions.push((x, y));
                        }
                    }

                    Ok(positions)
                }
                ((x1, y1), (x2, y2)) if x1 != x2 && y1 == y2 => {
                    let y = y1;
                    let mut positions = vec![start, end];

                    if x1 < x2 {
                        for x in x1 + 1..x2 {
                            positions.push((x, y));
                        }
                    } else {
                        for x in x2 + 1..x1 {
                            positions.push((x, y));
                        }
                    }

                    Ok(positions)
                }
                _ => Err(anyhow!(
                    "Not a vertical or horizontal line: {:?}, {:?}",
                    start,
                    end
                )),
            }
        }

        /// Simulates the dropping of a unit of sand.
        ///
        /// Returns the [Pos] of the settled sand, or [None] if the sand source is blocked, or if
        /// the sand falls off into the void.
        fn drop_sand_without_floor(&mut self) -> Option<Pos> {
            if self.obstacles.contains(&self.sand_src) {
                return None;
            }

            let (mut sand_x, mut sand_y) = self.sand_src;

            loop {
                // Check whether we are in the void.
                if sand_y >= self.max_y {
                    return None;
                }

                // Bottom
                if !self.obstacles.contains(&(sand_x, sand_y + 1)) {
                    sand_y += 1;

                    continue;
                }

                // Bottom-left
                if !self.obstacles.contains(&(sand_x - 1, sand_y + 1)) {
                    sand_x -= 1; // danger
                    sand_y += 1;

                    continue;
                }

                // Bottom-right
                if !self.obstacles.contains(&(sand_x + 1, sand_y + 1)) {
                    sand_x += 1;
                    sand_y += 1;

                    continue;
                }

                // Settle the sand.
                self.obstacles.insert((sand_x, sand_y));

                return Some((sand_x, sand_y));
            }
        }

        /// Simulates the dropping of a unit of sand, with an infinite floor at max y + 2.
        ///
        /// Returns the [Pos] of the settled sand, or [None] if the sand source is blocked.
        fn drop_sand_with_floor(&mut self) -> Option<Pos> {
            if self.obstacles.contains(&self.sand_src) {
                return None;
            }

            let (mut sand_x, mut sand_y) = self.sand_src;

            loop {
                // Check whether we have reached the floor.
                if sand_y + 1 == self.max_y + 2 {
                    self.obstacles.insert((sand_x, sand_y));

                    return Some((sand_x, sand_y));
                }

                // Bottom
                if !self.obstacles.contains(&(sand_x, sand_y + 1)) {
                    sand_y += 1;

                    continue;
                }

                // Bottom-left
                if !self.obstacles.contains(&(sand_x - 1, sand_y + 1)) {
                    sand_x -= 1; // danger
                    sand_y += 1;

                    continue;
                }

                // Bottom-right
                if !self.obstacles.contains(&(sand_x + 1, sand_y + 1)) {
                    sand_x += 1;
                    sand_y += 1;

                    continue;
                }

                // Settle the sand.
                self.obstacles.insert((sand_x, sand_y));

                return Some((sand_x, sand_y));
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"498,4 -> 498,6 -> 496,6
503,4 -> 502,4 -> 502,9 -> 494,9";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 24);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 93);
        }
    }
}
