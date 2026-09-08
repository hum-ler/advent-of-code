use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Result, bail};
    use pathfinding::prelude::{count_paths, dfs_reach};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let map = input.parse::<Map>()?;

        Ok(map
            .trailheads()
            .map(|trailhead| {
                dfs_reach(trailhead, |node| successors(node, &map))
                    .filter(|(row, col)| map.elevation[*row][*col] == 9)
                    .count()
            })
            .sum())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let map = input.parse::<Map>()?;

        Ok(map
            .trailheads()
            .map(|trailhead| {
                count_paths(
                    trailhead,
                    |node| successors(node, &map),
                    |(row, col)| map.elevation[*row][*col] == 9,
                )
            })
            .sum())
    }

    /// (row, col)
    type Pos = (usize, usize);

    struct Map {
        elevation: Vec<Vec<u32>>,
        size: usize,
    }

    impl std::str::FromStr for Map {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some(elevation) = s
                .lines()
                .map(|line| {
                    line.chars()
                        .map(|ch| ch.to_digit(10))
                        .collect::<Option<Vec<_>>>()
                })
                .collect::<Option<Vec<_>>>()
            else {
                bail!("Cannot convert every elevation to digit");
            };

            let size = elevation.len();
            if size == 0 {
                bail!("Input is empty");
            }

            if !elevation.iter().all(|row| row.len() == size) {
                bail!("Input is not square");
            }

            Ok(Self { elevation, size })
        }
    }

    impl Map {
        fn trailheads(&self) -> impl Iterator<Item = Pos> {
            self.elevation
                .iter()
                .enumerate()
                .flat_map(|(row, elevations)| {
                    elevations
                        .iter()
                        .enumerate()
                        .filter_map(move |(col, elevation)| (*elevation == 0).then_some((row, col)))
                })
        }
    }

    fn successors(node: &Pos, map: &Map) -> Vec<Pos> {
        let (row, col) = *node;
        let curr_elevation = map.elevation[row][col];

        let mut successors = Vec::new();

        if curr_elevation == 9 {
            return successors;
        }

        if row > 0 && map.elevation[row - 1][col] == curr_elevation + 1 {
            successors.push((row - 1, col));
        }
        if col + 1 < map.size && map.elevation[row][col + 1] == curr_elevation + 1 {
            successors.push((row, col + 1));
        }
        if row + 1 < map.size && map.elevation[row + 1][col] == curr_elevation + 1 {
            successors.push((row + 1, col));
        }
        if col > 0 && map.elevation[row][col - 1] == curr_elevation + 1 {
            successors.push((row, col - 1));
        }

        successors
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "89010123
78121874
87430965
96549874
45678903
32019012
01329801
10456732";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 36);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 81);
        }
    }
}
