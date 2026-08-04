use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::{HashSet, VecDeque};

    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        // Each garden plot is either reachable on an odd step or an even step, depending on its
        // distance from S. We want all garden plots reachable within 64 steps i.e. <=64, even.

        reachable_garden_plots(input, 64)
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        // The input is way too large to simulate.

        dbg!(input);

        todo!()
    }

    /// (row, col)
    type Pos = (usize, usize);

    enum Tile {
        GardenPlot,
        Rock,
    }

    impl TryFrom<char> for Tile {
        type Error = anyhow::Error;

        fn try_from(value: char) -> std::result::Result<Self, Self::Error> {
            match value {
                '.' | 'S' => Ok(Self::GardenPlot),
                '#' => Ok(Self::Rock),
                _ => Err(anyhow!("Invalid tile: {}", value)),
            }
        }
    }

    struct Map {
        tiles: Vec<Vec<Tile>>,
        size: usize,
        start_pos: Pos,
    }

    impl std::str::FromStr for Map {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let mut start_pos: Option<Pos> = None;

            let tiles = s
                .lines()
                .enumerate()
                .map(|(row, line)| {
                    line.char_indices()
                        .map(|(col, ch)| {
                            if ch == 'S' {
                                start_pos = Some((row, col));
                            }

                            ch.try_into()
                        })
                        .collect::<Result<Vec<_>>>()
                })
                .collect::<Result<Vec<_>>>()?;

            let size = tiles.len();
            if size == 0 {
                bail!("Input is empty");
            }

            if !tiles.iter().all(|row| row.len() == size) {
                bail!("Input is not square");
            }

            let Some(start_pos) = start_pos else {
                bail!("Cannot find start pos");
            };

            Ok(Self {
                tiles,
                size,
                start_pos,
            })
        }
    }

    fn reachable_garden_plots(input: &str, max_steps: u32) -> Result<usize> {
        let map = input.parse::<Map>()?;

        Ok(bfs_reachable_garden_plots(&map, max_steps))
    }

    fn bfs_reachable_garden_plots(map: &Map, max_steps: u32) -> usize {
        let parity = max_steps & 1;

        let mut reachable_garden_plots = HashSet::new();
        let mut rejected_tiles = HashSet::new();
        let mut queue = VecDeque::from([(map.start_pos, 0)]);

        while let Some(((row, col), steps)) = queue.pop_front() {
            if steps > max_steps {
                break;
            }

            match map.tiles[row][col] {
                Tile::GardenPlot => {
                    if steps & 1 == parity {
                        reachable_garden_plots.insert((row, col));
                    } else {
                        rejected_tiles.insert((row, col));
                    }

                    if row > 0
                        && !reachable_garden_plots.contains(&(row - 1, col))
                        && !rejected_tiles.contains(&(row - 1, col))
                        && !queue.iter().any(|(pos, _)| *pos == (row - 1, col))
                    {
                        queue.push_back(((row - 1, col), steps + 1));
                    }

                    if col + 1 < map.size
                        && !reachable_garden_plots.contains(&(row, col + 1))
                        && !rejected_tiles.contains(&(row, col + 1))
                        && !queue.iter().any(|(pos, _)| *pos == (row, col + 1))
                    {
                        queue.push_back(((row, col + 1), steps + 1));
                    }

                    if row + 1 < map.size
                        && !reachable_garden_plots.contains(&(row + 1, col))
                        && !rejected_tiles.contains(&(row + 1, col))
                        && !queue.iter().any(|(pos, _)| *pos == (row + 1, col))
                    {
                        queue.push_back(((row + 1, col), steps + 1));
                    }

                    if col > 0
                        && !reachable_garden_plots.contains(&(row, col - 1))
                        && !rejected_tiles.contains(&(row, col - 1))
                        && !queue.iter().any(|(pos, _)| *pos == (row, col - 1))
                    {
                        queue.push_back(((row, col - 1), steps + 1));
                    }
                }
                Tile::Rock => {
                    rejected_tiles.insert((row, col));
                }
            }
        }

        reachable_garden_plots.len()
    }

    /// (row, col)
    type InfPos = (i64, i64);

    #[allow(dead_code)]
    fn reachable_garden_plots_infinite(input: &str, max_steps: u32) -> Result<usize> {
        let map = input.parse::<Map>()?;

        Ok(bfs_reachable_garden_plots_infinite(&map, max_steps))
    }

    fn bfs_reachable_garden_plots_infinite(map: &Map, max_steps: u32) -> usize {
        let parity = max_steps & 1;

        let mut reachable_garden_plots = HashSet::new();
        let mut rejected_tiles = HashSet::new();

        let start_pos = (map.start_pos.0 as i64, map.start_pos.1 as i64);
        let mut queue = VecDeque::from([(start_pos, 0)]);

        while let Some(((row, col), steps)) = queue.pop_front() {
            if steps > max_steps {
                break;
            }

            let (rel_row, rel_col) = abs_to_rel_inf_pos((row, col), map.size);

            match map.tiles[rel_row][rel_col] {
                Tile::GardenPlot => {
                    if steps & 1 == parity {
                        reachable_garden_plots.insert((row, col));
                    } else {
                        rejected_tiles.insert((row, col));
                    }

                    if !reachable_garden_plots.contains(&(row - 1, col))
                        && !rejected_tiles.contains(&(row - 1, col))
                        && !queue.iter().any(|(pos, _)| *pos == (row - 1, col))
                    {
                        queue.push_back(((row - 1, col), steps + 1));
                    }

                    if !reachable_garden_plots.contains(&(row, col + 1))
                        && !rejected_tiles.contains(&(row, col + 1))
                        && !queue.iter().any(|(pos, _)| *pos == (row, col + 1))
                    {
                        queue.push_back(((row, col + 1), steps + 1));
                    }

                    if !reachable_garden_plots.contains(&(row + 1, col))
                        && !rejected_tiles.contains(&(row + 1, col))
                        && !queue.iter().any(|(pos, _)| *pos == (row + 1, col))
                    {
                        queue.push_back(((row + 1, col), steps + 1));
                    }

                    if !reachable_garden_plots.contains(&(row, col - 1))
                        && !rejected_tiles.contains(&(row, col - 1))
                        && !queue.iter().any(|(pos, _)| *pos == (row, col - 1))
                    {
                        queue.push_back(((row, col - 1), steps + 1));
                    }
                }
                Tile::Rock => {
                    rejected_tiles.insert((row, col));
                }
            }
        }

        reachable_garden_plots.len()
    }

    fn abs_to_rel_inf_pos(inf_pos: InfPos, map_size: usize) -> Pos {
        let (row, col) = inf_pos;

        let row = if row >= 0 {
            row as usize % map_size
        } else {
            (map_size - (row.unsigned_abs() as usize % map_size)) % map_size
        };

        let col = if col >= 0 {
            col as usize % map_size
        } else {
            (map_size - (col.unsigned_abs() as usize % map_size)) % map_size
        };

        (row, col)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "...........
.....###.#.
.###.##..#.
..#.#...#..
....#.#....
.##..S####.
.##..#...#.
.......##..
.##.#.####.
.##..##.##.
...........";

        #[test]
        fn example_1() {
            assert_eq!(reachable_garden_plots(INPUT, 6).unwrap(), 16);
        }

        #[test]
        fn test_2() {
            assert_eq!(abs_to_rel_inf_pos((0, 0), 11), (0, 0));
            assert_eq!(abs_to_rel_inf_pos((5, 5), 11), (5, 5));
            assert_eq!(abs_to_rel_inf_pos((10, 10), 11), (10, 10));
            assert_eq!(abs_to_rel_inf_pos((-1, -1), 11), (10, 10));
            assert_eq!(abs_to_rel_inf_pos((11, 11), 11), (0, 0));
            assert_eq!(abs_to_rel_inf_pos((-11, -11), 11), (0, 0));
        }

        #[test]
        fn example_2_a() {
            assert_eq!(reachable_garden_plots_infinite(INPUT, 6).unwrap(), 16);
            assert_eq!(reachable_garden_plots_infinite(INPUT, 10).unwrap(), 50);
            assert_eq!(reachable_garden_plots_infinite(INPUT, 50).unwrap(), 1594);
            assert_eq!(reachable_garden_plots_infinite(INPUT, 100).unwrap(), 6536);
        }

        #[test]
        #[ignore = "slow"]
        fn example_2_b() {
            assert_eq!(reachable_garden_plots_infinite(INPUT, 500).unwrap(), 167004);
            assert_eq!(
                reachable_garden_plots_infinite(INPUT, 1000).unwrap(),
                668697
            );

            // This is too large to use simulation.
            // assert_eq!(reachable_garden_plots_infinite(INPUT, 5000).unwrap(), 16733044);
        }
    }
}
