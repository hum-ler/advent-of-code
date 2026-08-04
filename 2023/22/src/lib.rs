use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{collections::HashSet, range::RangeInclusive, str::FromStr};

    use anyhow::{Result, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        //  z
        //  ↑   y
        //  | ↗
        //  +--→ x
        //
        // Let the position (0, 0, 0) represent both the unit cube, as well as the bottom surface of
        // the cube. Consider the brick that is a cuboid that runs from:
        //     i. x_lower -> x_upper
        //    ii. y_lower -> y_upper
        //   iii. z_lower -> z_upper
        // then the bottom surface would be:
        //   (x_lower -> x_upper) by (y_lower -> y_upper) at z_lower;
        // and the top surface would be:
        //   (x_lower -> x_upper) by (y_lower -> y_upper) at z_upper + 1.

        let mut bricks = input
            .lines()
            .map(str::parse::<Brick>)
            .collect::<Result<Vec<_>>>()?;

        settle(&mut bricks);

        let (supports, is_supported_by) = support_matrix(&bricks);

        Ok(supports
            .into_iter()
            .filter(|indices| {
                indices
                    .iter()
                    .all(|index| is_supported_by.get(*index).is_some_and(|v| v.len() > 1))
            })
            .count())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let mut bricks = input
            .lines()
            .map(str::parse::<Brick>)
            .collect::<Result<Vec<_>>>()?;

        settle(&mut bricks);

        let support_matrix = support_matrix(&bricks);

        Ok((0..bricks.len())
            .map(|index| falling_bricks_if_disintegrated(index, &support_matrix))
            .sum())
    }

    struct Pos {
        x: u32,
        y: u32,
        z: u32,
    }
    impl FromStr for Pos {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let coords = s
                .split_terminator(',')
                .map(str::parse::<u32>)
                .collect::<Result<Vec<_>, _>>()?;
            if coords.len() != 3 {
                bail!("Invalid pos: {}", s);
            }

            Ok(Self {
                x: coords[0],
                y: coords[1],
                z: coords[2],
            })
        }
    }

    #[derive(Clone, Copy, Eq, PartialEq)]
    struct Brick {
        x_range: RangeInclusive<u32>,
        y_range: RangeInclusive<u32>,
        z_range: RangeInclusive<u32>,
    }

    impl std::str::FromStr for Brick {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((end_1, end_2)) = s.split_once('~') else {
                bail!("Cannot split input into ends 1 and 2: {}", s);
            };

            let end_1 = end_1.parse::<Pos>()?;
            let end_2 = end_2.parse::<Pos>()?;

            let x_range = if end_1.x < end_2.x {
                (end_1.x..=end_2.x).into()
            } else {
                (end_2.x..=end_1.x).into()
            };
            let y_range = if end_1.y < end_2.y {
                (end_1.y..=end_2.y).into()
            } else {
                (end_2.y..=end_1.y).into()
            };
            let z_range = if end_1.z < end_2.z {
                (end_1.z..=end_2.z).into()
            } else {
                (end_2.z..=end_1.z).into()
            };

            Ok(Self {
                x_range,
                y_range,
                z_range,
            })
        }
    }

    impl Brick {
        /// Checks whether this [Brick] supports `other`.
        fn supports(&self, other: &Brick) -> bool {
            self.z_range.last + 1 == other.z_range.start && self.x_y_surface_intersects(other)
        }

        /// Checks whether the rectangular surface bounded by the x- and y-dimensions of this
        /// [Brick] intersects that of `other`.
        fn x_y_surface_intersects(&self, other: &Brick) -> bool {
            Self::range_intersects(&self.x_range, &other.x_range)
                && Self::range_intersects(&self.y_range, &other.y_range)
        }

        fn range_intersects(range: &RangeInclusive<u32>, other: &RangeInclusive<u32>) -> bool {
            range.contains(&other.start)
                || range.contains(&other.last)
                || other.contains(&range.start)
                || other.contains(&range.last)
        }
    }

    fn settle(bricks: &mut [Brick]) {
        bricks.sort_unstable_by_key(|brick| brick.z_range.start);

        for index in 0..bricks.len() {
            let (settled_bricks, falling_bricks) = bricks.split_at_mut(index);

            if let Some(brick) = falling_bricks.first_mut() {
                drop_brick(brick, settled_bricks);
            }
        }
    }

    /// Drops the given [Brick] as far as it can, along the z-direction.
    fn drop_brick(brick: &mut Brick, settled_bricks: &[Brick]) {
        while brick.z_range.start > 0 {
            for other in settled_bricks {
                if other.supports(brick) {
                    return;
                }
            }

            brick.z_range = (brick.z_range.start - 1..=brick.z_range.last - 1).into();
        }
    }

    /// Arranges the following information (for each [Brick] in `bricks`) by index:
    ///  i. which [Brick]s are supported by this [Brick];
    /// ii. which [Brick]s support this [Brick].
    fn support_matrix(bricks: &[Brick]) -> (Vec<HashSet<usize>>, Vec<HashSet<usize>>) {
        let mut supports: Vec<HashSet<usize>> = vec![Default::default(); bricks.len()];
        let mut is_supported_by: Vec<HashSet<usize>> = vec![Default::default(); bricks.len()];

        for (brick_index, brick) in bricks.iter().enumerate() {
            for (other_index, other) in bricks.iter().enumerate() {
                if brick == other {
                    continue;
                }

                if brick.supports(other) {
                    supports[brick_index].insert(other_index);
                    is_supported_by[other_index].insert(brick_index);
                }
            }
        }

        (supports, is_supported_by)
    }

    fn falling_bricks_if_disintegrated(
        index: usize,
        support_matrix: &(Vec<HashSet<usize>>, Vec<HashSet<usize>>),
    ) -> usize {
        let mut bricks_fallen_or_disintegrated = HashSet::from([index]);

        falling_bricks_if_disintegrated_helper(
            index,
            &mut bricks_fallen_or_disintegrated,
            support_matrix,
        );

        bricks_fallen_or_disintegrated.len() - 1 // minus the original disintegrated brick
    }

    fn falling_bricks_if_disintegrated_helper(
        index: usize,
        bricks_fallen_or_disintegrated: &mut HashSet<usize>,
        support_matrix: &(Vec<HashSet<usize>>, Vec<HashSet<usize>>),
    ) {
        let (supports, is_supported_by) = support_matrix;

        let falling_bricks = supports[index]
            .iter()
            .filter(|&index| (&is_supported_by[*index] - bricks_fallen_or_disintegrated).is_empty())
            .copied()
            .collect::<HashSet<_>>();

        bricks_fallen_or_disintegrated.extend(&falling_bricks);

        falling_bricks.into_iter().for_each(|index| {
            falling_bricks_if_disintegrated_helper(
                index,
                bricks_fallen_or_disintegrated,
                support_matrix,
            )
        });
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "1,0,1~1,2,1
0,0,2~2,0,2
0,2,3~2,2,3
0,0,4~0,2,4
2,0,5~2,2,5
0,1,6~2,1,6
1,1,8~1,1,9";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 5);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 7);
        }
    }
}
