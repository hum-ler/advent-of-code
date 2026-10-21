use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::HashSet;

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let mut grid = input
            .lines()
            .map(|line| line.chars().map(Tile::try_from).collect::<Result<Vec<_>>>())
            .collect::<Result<Vec<_>>>()?;

        let mut history = HashSet::new();
        history.insert(grid.clone());

        loop {
            grid = evolve(grid);
            if !history.insert(grid.clone()) {
                break;
            }
        }

        Ok(biodiversity_rating(&grid))
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        simulate_with_recursion(input, 200)
    }

    #[derive(Clone, Copy, Eq, Hash, PartialEq)]
    enum Tile {
        Bug,
        EmptySpace,
    }

    impl TryFrom<char> for Tile {
        type Error = anyhow::Error;

        fn try_from(value: char) -> std::result::Result<Self, Self::Error> {
            match value {
                '#' => Ok(Tile::Bug),
                '.' => Ok(Tile::EmptySpace),
                _ => Err(anyhow!("Invalid tile: {}", value)),
            }
        }
    }

    /// (row, col)
    type Pos = (usize, usize);

    fn evolve(mut grid: Vec<Vec<Tile>>) -> Vec<Vec<Tile>> {
        let snapshot = grid.clone();

        grid.iter_mut().enumerate().for_each(|(row, tiles)| {
            tiles.iter_mut().enumerate().for_each(|(col, tile)| {
                *tile = match (*tile, count_bug_neighbours((row, col), &snapshot)) {
                    (Tile::Bug, 1) | (Tile::EmptySpace, 1..=2) => Tile::Bug,
                    _ => Tile::EmptySpace,
                };
            });
        });

        grid
    }

    /// Counts the bugs in neighbouring positions in 4 directions.
    ///
    /// Assumes the grid is 5x5.
    fn count_bug_neighbours(pos: Pos, grid: &[Vec<Tile>]) -> u8 {
        let (row, col) = pos;

        let mut bug_neighbours = 0;
        if row > 0 && grid[row - 1][col] == Tile::Bug {
            bug_neighbours += 1;
        }
        if col < 4 && grid[row][col + 1] == Tile::Bug {
            bug_neighbours += 1;
        }
        if row < 4 && grid[row + 1][col] == Tile::Bug {
            bug_neighbours += 1;
        }
        if col > 0 && grid[row][col - 1] == Tile::Bug {
            bug_neighbours += 1;
        }

        bug_neighbours
    }

    fn biodiversity_rating(grid: &[Vec<Tile>]) -> u32 {
        grid.iter()
            .flatten()
            .enumerate()
            .filter_map(|(index, tile)| (*tile == Tile::Bug).then_some(1 << index))
            .sum()
    }

    /// (level, index)
    type RecursivePos = (i32, usize);

    type BugsGrid = HashSet<RecursivePos>;

    fn simulate_with_recursion(input: &str, duration: u32) -> Result<usize> {
        let mut bugs_grid = input
            .lines()
            .flat_map(|line| line.chars().map(Tile::try_from))
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .enumerate()
            .filter_map(|(index, tile)| (tile == Tile::Bug).then_some((0, index)))
            .collect::<BugsGrid>();

        for _ in 0..duration {
            bugs_grid = evolve_with_recursion(bugs_grid);
        }

        Ok(bugs_grid.len())
    }

    fn evolve_with_recursion(mut grid: BugsGrid) -> BugsGrid {
        let snapshot = grid.clone();

        let (min_level, max_level) = grid.iter().fold((i32::MAX, i32::MIN), |acc, pos| {
            (std::cmp::min(acc.0, pos.0), std::cmp::max(acc.1, pos.0))
        });

        for level in min_level - 1..=max_level + 1 {
            for index in 0..25 {
                if index == 12 {
                    continue;
                }

                match (
                    snapshot.contains(&(level, index)),
                    count_bug_neighbours_recursive((level, index), &snapshot),
                ) {
                    (true, 1) | (false, 1..=2) => {
                        grid.insert((level, index));
                    }
                    _ => {
                        grid.remove(&(level, index));
                    }
                }
            }
        }

        grid
    }

    fn count_bug_neighbours_recursive(pos: RecursivePos, grid: &BugsGrid) -> usize {
        let (level, index) = pos;

        // +----+----+---------+----+----+
        // |  0 |  1 |    2    |  3 |  4 |
        // +----+----+---------+----+----+
        // |  5 |  6 |    7    |  8 |  9 |
        // +----+----+-+-+-+-+-+----+----+
        // |    |    |A|B|C|D|E|    |    |
        // |    |    +-+-+-+-+-+    |    |
        // |    |    |F|G|H|I|J|    |    |
        // |    |    +-+-+-+-+-+    |    |
        // | 10 | 11 |K|L|?|N|O| 13 | 14 |
        // |    |    +-+-+-+-+-+    |    |
        // |    |    |P|Q|R|S|T|    |    |
        // |    |    +-+-+-+-+-+    |    |
        // |    |    |U|V|W|X|Y|    |    |
        // +----+----+-+-+-+-+-+----+----+
        // | 15 | 16 |   17    | 18 | 19 |
        // +----+----+---------+----+----+
        // | 20 | 21 |   22    | 23 | 24 |
        // +----+----+---------+----+----+

        match index {
            0 => count_bools(&[
                grid.contains(&(level - 1, 7)),
                grid.contains(&(level, 1)),
                grid.contains(&(level, 5)),
                grid.contains(&(level - 1, 11)),
            ]),
            1 => count_bools(&[
                grid.contains(&(level - 1, 7)),
                grid.contains(&(level, 2)),
                grid.contains(&(level, 6)),
                grid.contains(&(level, 0)),
            ]),
            2 => count_bools(&[
                grid.contains(&(level - 1, 7)),
                grid.contains(&(level, 3)),
                grid.contains(&(level, 7)),
                grid.contains(&(level, 1)),
            ]),
            3 => count_bools(&[
                grid.contains(&(level - 1, 7)),
                grid.contains(&(level, 4)),
                grid.contains(&(level, 8)),
                grid.contains(&(level, 2)),
            ]),
            4 => count_bools(&[
                grid.contains(&(level - 1, 7)),
                grid.contains(&(level - 1, 13)),
                grid.contains(&(level, 9)),
                grid.contains(&(level, 3)),
            ]),
            5 => count_bools(&[
                grid.contains(&(level, 0)),
                grid.contains(&(level, 6)),
                grid.contains(&(level, 10)),
                grid.contains(&(level - 1, 11)),
            ]),
            6 => count_bools(&[
                grid.contains(&(level, 1)),
                grid.contains(&(level, 7)),
                grid.contains(&(level, 11)),
                grid.contains(&(level, 5)),
            ]),
            7 => count_bools(&[
                grid.contains(&(level, 2)),
                grid.contains(&(level, 8)),
                grid.contains(&(level + 1, 0)),
                grid.contains(&(level + 1, 1)),
                grid.contains(&(level + 1, 2)),
                grid.contains(&(level + 1, 3)),
                grid.contains(&(level + 1, 4)),
                grid.contains(&(level, 6)),
            ]),
            8 => count_bools(&[
                grid.contains(&(level, 3)),
                grid.contains(&(level, 9)),
                grid.contains(&(level, 13)),
                grid.contains(&(level, 7)),
            ]),
            9 => count_bools(&[
                grid.contains(&(level, 4)),
                grid.contains(&(level - 1, 13)),
                grid.contains(&(level, 14)),
                grid.contains(&(level, 8)),
            ]),
            10 => count_bools(&[
                grid.contains(&(level, 5)),
                grid.contains(&(level, 11)),
                grid.contains(&(level, 15)),
                grid.contains(&(level - 1, 11)),
            ]),
            11 => count_bools(&[
                grid.contains(&(level, 6)),
                grid.contains(&(level + 1, 0)),
                grid.contains(&(level + 1, 5)),
                grid.contains(&(level + 1, 10)),
                grid.contains(&(level + 1, 15)),
                grid.contains(&(level + 1, 20)),
                grid.contains(&(level, 16)),
                grid.contains(&(level, 10)),
            ]),
            12 => unreachable!("index cannot be 12"),
            13 => count_bools(&[
                grid.contains(&(level, 8)),
                grid.contains(&(level, 14)),
                grid.contains(&(level, 18)),
                grid.contains(&(level + 1, 4)),
                grid.contains(&(level + 1, 9)),
                grid.contains(&(level + 1, 14)),
                grid.contains(&(level + 1, 19)),
                grid.contains(&(level + 1, 24)),
            ]),
            14 => count_bools(&[
                grid.contains(&(level, 9)),
                grid.contains(&(level - 1, 13)),
                grid.contains(&(level, 19)),
                grid.contains(&(level, 13)),
            ]),
            15 => count_bools(&[
                grid.contains(&(level, 10)),
                grid.contains(&(level, 16)),
                grid.contains(&(level, 20)),
                grid.contains(&(level - 1, 11)),
            ]),
            16 => count_bools(&[
                grid.contains(&(level, 11)),
                grid.contains(&(level, 17)),
                grid.contains(&(level, 21)),
                grid.contains(&(level, 15)),
            ]),
            17 => count_bools(&[
                grid.contains(&(level + 1, 20)),
                grid.contains(&(level + 1, 21)),
                grid.contains(&(level + 1, 22)),
                grid.contains(&(level + 1, 23)),
                grid.contains(&(level + 1, 24)),
                grid.contains(&(level, 18)),
                grid.contains(&(level, 22)),
                grid.contains(&(level, 16)),
            ]),
            18 => count_bools(&[
                grid.contains(&(level, 13)),
                grid.contains(&(level, 19)),
                grid.contains(&(level, 23)),
                grid.contains(&(level, 17)),
            ]),
            19 => count_bools(&[
                grid.contains(&(level, 14)),
                grid.contains(&(level - 1, 13)),
                grid.contains(&(level, 24)),
                grid.contains(&(level, 18)),
            ]),
            20 => count_bools(&[
                grid.contains(&(level, 15)),
                grid.contains(&(level, 21)),
                grid.contains(&(level - 1, 17)),
                grid.contains(&(level - 1, 11)),
            ]),
            21 => count_bools(&[
                grid.contains(&(level, 16)),
                grid.contains(&(level, 22)),
                grid.contains(&(level - 1, 17)),
                grid.contains(&(level, 20)),
            ]),
            22 => count_bools(&[
                grid.contains(&(level, 17)),
                grid.contains(&(level, 23)),
                grid.contains(&(level - 1, 17)),
                grid.contains(&(level, 21)),
            ]),
            23 => count_bools(&[
                grid.contains(&(level, 18)),
                grid.contains(&(level, 24)),
                grid.contains(&(level - 1, 17)),
                grid.contains(&(level, 22)),
            ]),
            24 => count_bools(&[
                grid.contains(&(level, 19)),
                grid.contains(&(level - 1, 13)),
                grid.contains(&(level - 1, 17)),
                grid.contains(&(level, 23)),
            ]),
            _ => unreachable!("index cannot be {}", index),
        }
    }

    fn count_bools(slice: &[bool]) -> usize {
        slice.iter().filter(|&value| *value).count()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"....#
#..#.
#..##
..#..
#....";

            assert_eq!(part_1(input).unwrap(), 2129920);
        }

        #[test]
        fn example_2() {
            let input = r"....#
#..#.
#..##
..#..
#....";

            assert_eq!(simulate_with_recursion(input, 10).unwrap(), 99);
        }
    }
}
