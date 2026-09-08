use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Result, anyhow, bail};
    use itertools::Itertools;
    use pathfinding::directed::bfs::bfs;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        // Since there is only a single path in the maze, there is also only 1 possible shortest
        // path. A cheat only makes sense if you can connect 2 points in the shortest path. So, once
        // you get all the nodes in the shortest path, just scan through the nodes to see if the
        // distance between the 2 nodes is less than or equals to 2 (and they are not already
        // connected by that single node between).

        cheats_with_min_savings(input, 2, 100)
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        cheats_with_min_savings(input, 20, 100)
    }

    type Pos = (usize, usize);

    #[derive(Clone, Copy, Eq, Hash, PartialEq)]
    enum Tile {
        Track,
        Wall,
        Start,
        End,
    }

    impl TryFrom<char> for Tile {
        type Error = anyhow::Error;

        fn try_from(value: char) -> std::result::Result<Self, Self::Error> {
            match value {
                '.' => Ok(Self::Track),
                '#' => Ok(Self::Wall),
                'S' => Ok(Self::Start),
                'E' => Ok(Self::End),
                _ => Err(anyhow!("Invalid tile: {}", value)),
            }
        }
    }

    struct Racetrack {
        tiles: Vec<Vec<Tile>>,
        start: Pos,
        end: Pos,
    }

    impl std::str::FromStr for Racetrack {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let tiles = s
                .lines()
                .map(|line| line.chars().map(Tile::try_from).collect::<Result<Vec<_>>>())
                .collect::<Result<Vec<_>>>()?;
            if s.is_empty() {
                bail!("Input is empty");
            }

            let cols = tiles.first().map_or_default(Vec::len);
            if cols == 0 {
                bail!("Input is empty");
            }
            if !tiles.iter().all(|row| row.len() == cols) {
                bail!("Input is not rectangular");
            }

            let Some(start) = tiles.iter().enumerate().find_map(|(row, tiles)| {
                tiles
                    .iter()
                    .enumerate()
                    .find_map(|(col, tile)| matches!(tile, Tile::Start).then_some(col))
                    .map(|col| (row, col))
            }) else {
                bail!("Cannot find S");
            };

            let Some(end) = tiles.iter().enumerate().find_map(|(row, tiles)| {
                tiles
                    .iter()
                    .enumerate()
                    .find_map(|(col, tile)| matches!(tile, Tile::End).then_some(col))
                    .map(|col| (row, col))
            }) else {
                bail!("Cannot find E");
            };

            Ok(Self { tiles, start, end })
        }
    }

    impl Racetrack {
        fn shortest_path(&self) -> Option<Vec<Pos>> {
            bfs(
                &self.start,
                |node| self.successors(node),
                |node| *node == self.end,
            )
        }

        fn successors(&self, node: &Pos) -> Vec<Pos> {
            let (row, col) = *node;

            let mut successors = Vec::new();

            if !matches!(self.tiles[row - 1][col], Tile::Wall) {
                successors.push((row - 1, col));
            }
            if !matches!(self.tiles[row][col + 1], Tile::Wall) {
                successors.push((row, col + 1));
            }
            if !matches!(self.tiles[row + 1][col], Tile::Wall) {
                successors.push((row + 1, col));
            }
            if !matches!(self.tiles[row][col - 1], Tile::Wall) {
                successors.push((row, col - 1));
            }

            successors
        }
    }

    /// Finds the total number of cheats that cuts time on the shortest path by up to `min_savings`
    /// picoseconds. Each cheat can extend up to `max_cheat_distance` picoseconds.
    ///
    /// Note that time and distance are interchangeable in this context, because it takes 1
    /// picosecond to traverse 1 tile.
    fn cheats_with_min_savings(
        input: &str,
        max_cheat_distance: usize,
        min_savings: usize,
    ) -> Result<usize> {
        let racetrack = input.parse::<Racetrack>()?;

        let Some(shortest_path) = racetrack.shortest_path() else {
            bail!("Cannot find shortest path");
        };

        Ok((0..shortest_path.len())
            .array_combinations()
            .filter(|[index_1, index_2]| {
                savings(*index_1, *index_2, &shortest_path, max_cheat_distance)
                    .is_some_and(|savings| savings >= min_savings)
            })
            .count())
    }

    fn manhattan_distance(pos: Pos, other: Pos) -> usize {
        pos.0.abs_diff(other.0) + pos.1.abs_diff(other.1)
    }

    fn savings(
        cheat_start_index: usize,
        cheat_end_index: usize,
        shortest_path: &[Pos],
        max_cheat_distance: usize,
    ) -> Option<usize> {
        let orig_distance = cheat_start_index.abs_diff(cheat_end_index);

        let physical_distance = manhattan_distance(
            *shortest_path.get(cheat_start_index)?,
            *shortest_path.get(cheat_end_index)?,
        );

        // Checks if the cheat is possible, and if so, the original distance is reduced to a single
        // jump of the physical distance.
        (physical_distance < orig_distance && physical_distance <= max_cheat_distance)
            .then_some(orig_distance - physical_distance)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "###############
#...#...#.....#
#.#.#.#.#.###.#
#S#...#.#.#...#
#######.#.#.###
#######.#.#...#
#######.#.###.#
###..E#...#...#
###.#######.###
#...###...#...#
#.#####.#.###.#
#.#...#.#.#...#
#.#.#.#.#.#.###
#...#...#...###
###############";

        #[test]
        fn example_1() {
            assert_eq!(cheats_with_min_savings(INPUT, 2, 64).unwrap(), 1);
            assert_eq!(cheats_with_min_savings(INPUT, 2, 2).unwrap(), 44);
        }

        #[test]
        fn example_2() {
            assert_eq!(cheats_with_min_savings(INPUT, 20, 76).unwrap(), 3);
            assert_eq!(cheats_with_min_savings(INPUT, 20, 50).unwrap(), 285);
        }
    }
}
