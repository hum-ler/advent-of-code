use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{
        cmp::{max, min},
        ops::Range,
        str::FromStr,
    };

    use anyhow::{Result, anyhow};
    use itertools::Itertools;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let nanobots = input
            .lines()
            .map(str::parse::<Nanobot>)
            .collect::<Result<Vec<_>>>()?;

        let Some(strongest) = nanobots.iter().max_by_key(|&nanobot| nanobot.range) else {
            return Err(anyhow!("Cannot find nanobot with largest range"));
        };

        Ok(nanobots
            .iter()
            .filter(|&nanobot| strongest.range_contains(&nanobot.pos))
            .count())
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        // Start with a cube (side 2^n) that contains all nanobots. Split the cube into
        // 8 equal smaller cubes, keeping the ones that intersect with the most nanobot ranges.
        // Repeat the splitting until we arrive at the cube (pos) of size 1x1x1.

        let nanobots = input.lines().map(str::parse).collect::<Result<Vec<_>>>()?;

        let containing_cube = get_containing_cube(&nanobots);

        let mut intersect_counts = vec![(containing_cube, nanobots.len())];
        loop {
            // Check if we are done (cube size is 1 i.e. pos).
            if let Some((cube, _)) = intersect_counts.first()
                && cube.size == 1
            {
                break;
            }

            // Split each cube into 8, find the intersect count, and retain only those ones with the
            // highest count.
            intersect_counts = intersect_counts
                .into_iter()
                .map(|(cube, _)| {
                    let Some(split_cubes) = cube.split() else {
                        return Err(anyhow!("Cannot split cube"));
                    };

                    split_cubes
                        .into_iter()
                        .map(|cube| {
                            Ok((
                                cube,
                                nanobots
                                    .iter()
                                    .filter(|nanobot| intersects(&cube, nanobot))
                                    .count(),
                            ))
                        })
                        .collect::<Result<Vec<_>>>()
                })
                .flatten_ok()
                .collect::<Result<Vec<_>>>()?
                .into_iter()
                .max_set_by_key(|t| t.1);
        }

        // Find the nearest to origin.
        intersect_counts
            .into_iter()
            .map(|(cube, _)| {
                cube.anchor.0.unsigned_abs()
                    + cube.anchor.1.unsigned_abs()
                    + cube.anchor.2.unsigned_abs()
            })
            .min()
            .ok_or(anyhow!("Cannot find pos in range of most nanobots"))
    }

    type Pos = (i32, i32, i32);

    struct Nanobot {
        pos: Pos,
        range: u32,
    }

    impl FromStr for Nanobot {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((pos, range)) = s.strip_prefix("pos=<").and_then(|s| s.split_once(">, r="))
            else {
                return Err(anyhow!("Cannot split input into pos and range: {}", s));
            };

            let &[x, y, z] = pos
                .split_terminator(',')
                .map(str::parse)
                .collect::<Result<Vec<_>, _>>()?
                .as_slice()
            else {
                return Err(anyhow!("Cannot split input into x, y and z: {}", pos));
            };

            let range = range.parse()?;

            Ok(Self {
                pos: (x, y, z),
                range,
            })
        }
    }

    impl Nanobot {
        fn range_contains(&self, pos: &Pos) -> bool {
            Self::manhatten_distance(&self.pos, pos) <= self.range
        }

        fn manhatten_distance(pos: &Pos, other: &Pos) -> u32 {
            pos.0.abs_diff(other.0) + pos.1.abs_diff(other.1) + pos.2.abs_diff(other.2)
        }
    }

    #[derive(Clone, Copy, Debug)]
    struct Cube {
        /// The corner [Pos] of the [Cube], whose coordinates are minimum in each axis.
        anchor: Pos,

        /// The size of the [Cube], which must be a power of 2 and greater than 0.
        size: u32,
    }

    impl Cube {
        fn split(self) -> Option<[Self; 8]> {
            if self.size <= 1 || !self.size.is_power_of_two() {
                return None;
            }

            let size = self.size / 2;
            [
                self.anchor,
                (self.anchor.0 + size as i32, self.anchor.1, self.anchor.2),
                (self.anchor.0, self.anchor.1 + size as i32, self.anchor.2),
                (self.anchor.0, self.anchor.1, self.anchor.2 + size as i32),
                (
                    self.anchor.0 + size as i32,
                    self.anchor.1 + size as i32,
                    self.anchor.2,
                ),
                (
                    self.anchor.0 + size as i32,
                    self.anchor.1,
                    self.anchor.2 + size as i32,
                ),
                (
                    self.anchor.0,
                    self.anchor.1 + size as i32,
                    self.anchor.2 + size as i32,
                ),
                (
                    self.anchor.0 + size as i32,
                    self.anchor.1 + size as i32,
                    self.anchor.2 + size as i32,
                ),
            ]
            .into_iter()
            .map(|anchor| Self { anchor, size })
            .collect_array()
        }

        fn span(&self) -> (Range<i32>, Range<i32>, Range<i32>) {
            (
                self.anchor.0..self.anchor.0 + self.size as i32,
                self.anchor.1..self.anchor.1 + self.size as i32,
                self.anchor.2..self.anchor.2 + self.size as i32,
            )
        }
    }

    /// Checks whether the given [Cube] intersects the range of the given [Nanobot].
    fn intersects(cube: &Cube, nanobot: &Nanobot) -> bool {
        let (x_range, y_range, z_range) = cube.span();
        let (x, y, z) = nanobot.pos;

        // For each axis, find the projection of the nanobot pos (*) onto the nearest surface on the
        // cube (<-- -->):
        //
        //   *  <--   -->
        //      ^
        //
        //      <-- * -->
        //          ^
        //
        //      <--   -->  *
        //              ^

        let x_projection = max(min(x_range.end - 1, x), x_range.start);
        let y_projection = max(min(y_range.end - 1, y), y_range.start);
        let z_projection = max(min(z_range.end - 1, z), z_range.start);

        nanobot.range_contains(&(x_projection, y_projection, z_projection))
    }

    /// Finds the smallest [Cube] (side is power of 2) which can contain all the given [Nanobot]s.
    fn get_containing_cube(nanobots: &[Nanobot]) -> Cube {
        let bounding_box = nanobots.iter().fold(
            (
                (i32::MAX, i32::MAX, i32::MAX),
                (i32::MIN, i32::MIN, i32::MIN),
            ),
            |acc, nanobot| {
                (
                    (
                        min(acc.0.0, nanobot.pos.0),
                        min(acc.0.1, nanobot.pos.1),
                        min(acc.0.2, nanobot.pos.2),
                    ),
                    (
                        max(acc.1.0, nanobot.pos.0),
                        max(acc.1.1, nanobot.pos.1),
                        max(acc.1.2, nanobot.pos.2),
                    ),
                )
            },
        );
        let size_lower_bound = max(
            max(
                bounding_box.1.0.abs_diff(bounding_box.0.0),
                bounding_box.1.1.abs_diff(bounding_box.0.1),
            ),
            bounding_box.1.2.abs_diff(bounding_box.0.2),
        );

        Cube {
            anchor: bounding_box.0,
            size: size_lower_bound.next_power_of_two(),
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"pos=<0,0,0>, r=4
pos=<1,0,0>, r=1
pos=<4,0,0>, r=3
pos=<0,2,0>, r=1
pos=<0,5,0>, r=3
pos=<0,0,3>, r=1
pos=<1,1,1>, r=1
pos=<1,1,2>, r=1
pos=<1,3,1>, r=1";

            assert_eq!(part_1(input).unwrap(), 7);
        }

        #[test]
        fn example_2() {
            let input = r"pos=<10,12,12>, r=2
pos=<12,14,12>, r=2
pos=<16,12,12>, r=4
pos=<14,14,14>, r=6
pos=<50,50,50>, r=200
pos=<10,10,10>, r=5";

            assert_eq!(part_2(input).unwrap(), 36);
        }
    }
}
