use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

mod solution {
    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let mut region = input.parse::<Region>()?;

        let mut steps = 1; // include the call that returns 0

        while move_sea_cucumbers(&mut region) > 0 {
            steps += 1;
        }

        Ok(steps)
    }

    struct Region {
        positions: Vec<Vec<char>>,
        rows: usize,
        cols: usize,
    }

    impl std::str::FromStr for Region {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let positions = s
                .lines()
                .map(|line| {
                    line.chars()
                        .map(|ch| match ch {
                            '>' | 'v' | '.' => Ok(ch),
                            _ => Err(anyhow!("Invalid position: {}", ch)),
                        })
                        .collect::<Result<Vec<_>>>()
                })
                .collect::<Result<Vec<_>>>()?;

            let rows = positions.len();
            let cols = positions.first().map_or(0, Vec::len);

            if rows == 0 || cols == 0 {
                bail!("Empty input: {}", s);
            }

            if positions.iter().any(|row| row.len() != cols) {
                bail!("Input is not a rectangle");
            }

            Ok(Self {
                positions,
                rows,
                cols,
            })
        }
    }

    /// Moves the sea cucumbers.
    ///
    /// Returns the number of sea cucumbers that moved.
    fn move_sea_cucumbers(region: &mut Region) -> u32 {
        move_east_facing_sea_cucumbers(region) + move_south_facing_sea_cucumbers(region)
    }

    /// Moves the east-facing sea cucumbers.
    ///
    /// Returns the number of sea cucumbers that moved.
    fn move_east_facing_sea_cucumbers(region: &mut Region) -> u32 {
        let snapshot = region.positions.clone();

        let mut sea_cucumbers_moved = 0;

        snapshot.iter().enumerate().for_each(|(row, positions)| {
            positions.iter().enumerate().for_each(|(col, position)| {
                if *position == '>' {
                    let target_col = if col + 1 == region.cols { 0 } else { col + 1 };

                    if snapshot[row][target_col] == '.' {
                        region.positions[row][target_col] = '>';
                        region.positions[row][col] = '.';

                        sea_cucumbers_moved += 1;
                    }
                }
            });
        });

        sea_cucumbers_moved
    }

    /// Moves the south-facing sea cucumbers.
    ///
    /// Returns the number of sea cucumbers that moved.
    fn move_south_facing_sea_cucumbers(region: &mut Region) -> u32 {
        let snapshot = region.positions.clone();

        let mut sea_cucumbers_moved = 0;

        snapshot.iter().enumerate().for_each(|(row, positions)| {
            positions.iter().enumerate().for_each(|(col, position)| {
                if *position == 'v' {
                    let target_row = if row + 1 == region.rows { 0 } else { row + 1 };

                    if snapshot[target_row][col] == '.' {
                        region.positions[target_row][col] = 'v';
                        region.positions[row][col] = '.';

                        sea_cucumbers_moved += 1;
                    }
                }
            });
        });

        sea_cucumbers_moved
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = "v...>>.vv>
.vv>>.vv..
>>.>v>...v
>>v>>.>.v.
v>v.vv.v..
>.>>..v...
.vv..>.>v.
v.v..>>v.v
....v..v.>";

            assert_eq!(part_1(input).unwrap(), 58);
        }
    }
}
