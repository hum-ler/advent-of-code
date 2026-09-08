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
        cmp::Ordering,
        collections::{HashMap, HashSet},
    };

    use anyhow::{Result, bail};
    use itertools::Itertools;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let map = input.parse::<Map>()?;

        Ok(find_all_antinodes(&map).len())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let map = input.parse::<Map>()?;

        Ok(find_all_antinodes_with_harmonics(&map).len())
    }

    /// (row, col)
    type Pos = (usize, usize);

    struct Map {
        antennae: HashMap<char, Vec<Pos>>,
        rows: usize,
        cols: usize,
    }

    impl std::str::FromStr for Map {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let lines = s.lines().collect::<Vec<_>>();

            let rows = lines.len();
            if rows == 0 {
                bail!("Input is empty");
            }

            let cols = lines.first().map_or(0, |line| line.chars().count());
            if cols == 0 {
                bail!("Input is empty");
            }
            if !lines.iter().all(|line| line.chars().count() == cols) {
                bail!("Input is not rectangular");
            }

            let mut antennae: HashMap<char, Vec<(usize, usize)>> = Default::default();

            lines.into_iter().enumerate().for_each(|(row, line)| {
                line.char_indices().for_each(|(col, ch)| match ch {
                    '.' => {}
                    _ => antennae.entry(ch).or_default().push((row, col)),
                });
            });

            Ok(Self {
                antennae,
                rows,
                cols,
            })
        }
    }

    fn find_all_antinodes(map: &Map) -> HashSet<Pos> {
        map.antennae
            .values()
            .flat_map(|antennae| {
                antennae
                    .iter()
                    .array_combinations()
                    .flat_map(|[antenna, other]| find_antinodes(antenna, other, map))
            })
            .collect()
    }

    fn find_antinodes(antenna: &Pos, other: &Pos, map: &Map) -> Vec<Pos> {
        let row_diff = antenna.0.abs_diff(other.0);
        let col_diff = antenna.1.abs_diff(other.1);

        let antinodes = match (antenna.0.cmp(&other.0), antenna.1.cmp(&other.1)) {
            // antenna
            //     other
            (Ordering::Less | Ordering::Equal, Ordering::Less | Ordering::Equal) => {
                let top_left = antenna
                    .0
                    .checked_sub(row_diff)
                    .and_then(|row| antenna.1.checked_sub(col_diff).map(|col| (row, col)));
                let bottom_right = {
                    let row = other.0 + row_diff;
                    let col = other.1 + col_diff;

                    (row < map.rows && col < map.cols).then_some((row, col))
                };

                (top_left, bottom_right)
            }

            // other
            //     antenna
            (Ordering::Greater | Ordering::Equal, Ordering::Greater | Ordering::Equal) => {
                let top_left = other
                    .0
                    .checked_sub(row_diff)
                    .and_then(|row| other.1.checked_sub(col_diff).map(|col| (row, col)));
                let bottom_right = {
                    let row = antenna.0 + row_diff;
                    let col = antenna.1 + col_diff;

                    (row < map.rows && col < map.cols).then_some((row, col))
                };

                (top_left, bottom_right)
            }

            //     other
            // antenna
            (Ordering::Greater, Ordering::Less) => {
                let top_right = {
                    let col = other.1 + col_diff;

                    if col < map.cols {
                        other.0.checked_sub(row_diff).map(|row| (row, col))
                    } else {
                        None
                    }
                };
                let bottom_left = {
                    let row = antenna.0 + row_diff;

                    if row < map.rows {
                        antenna.1.checked_sub(col_diff).map(|col| (row, col))
                    } else {
                        None
                    }
                };

                (top_right, bottom_left)
            }

            //     antenna
            // other
            (Ordering::Less, Ordering::Greater) => {
                let top_right = {
                    let col = antenna.1 + col_diff;

                    if col < map.cols {
                        antenna.0.checked_sub(row_diff).map(|row| (row, col))
                    } else {
                        None
                    }
                };
                let bottom_left = {
                    let row = other.0 + row_diff;

                    if row < map.rows {
                        other.1.checked_sub(col_diff).map(|col| (row, col))
                    } else {
                        None
                    }
                };

                (top_right, bottom_left)
            }
        };

        match antinodes {
            (None, None) => Vec::new(),
            (None, Some(second)) => vec![second],
            (Some(first), None) => vec![first],
            (Some(first), Some(second)) => vec![first, second],
        }
    }

    fn find_all_antinodes_with_harmonics(map: &Map) -> HashSet<Pos> {
        map.antennae
            .values()
            .flat_map(|antennae| {
                antennae
                    .iter()
                    .array_combinations()
                    .flat_map(|[antenna, other]| find_antinodes_with_harmonics(antenna, other, map))
            })
            .collect()
    }

    fn find_antinodes_with_harmonics(antenna: &Pos, other: &Pos, map: &Map) -> Vec<Pos> {
        let mut antinodes = vec![*antenna, *other];

        let row_diff = antenna.0.abs_diff(other.0);
        let col_diff = antenna.1.abs_diff(other.1);

        match (antenna.0.cmp(&other.0), antenna.1.cmp(&other.1)) {
            // antenna
            //     other
            (Ordering::Less | Ordering::Equal, Ordering::Less | Ordering::Equal) => {
                // Top-left
                let (mut row, mut col) = *antenna;

                while let Some(next_row) = row.checked_sub(row_diff)
                    && let Some(next_col) = col.checked_sub(col_diff)
                {
                    row = next_row;
                    col = next_col;

                    antinodes.push((row, col));
                }

                // Bottom-right
                let (mut row, mut col) = *other;

                while let next_row = row + row_diff
                    && let next_col = col + col_diff
                    && next_row < map.rows
                    && next_col < map.cols
                {
                    row = next_row;
                    col = next_col;

                    antinodes.push((row, col));
                }
            }

            // other
            //     antenna
            (Ordering::Greater | Ordering::Equal, Ordering::Greater | Ordering::Equal) => {
                // Top-left
                let (mut row, mut col) = *other;

                while let Some(next_row) = row.checked_sub(row_diff)
                    && let Some(next_col) = col.checked_sub(col_diff)
                {
                    row = next_row;
                    col = next_col;

                    antinodes.push((row, col));
                }

                // Bottom-right
                let (mut row, mut col) = *antenna;

                while let next_row = row + row_diff
                    && let next_col = col + col_diff
                    && next_row < map.rows
                    && next_col < map.cols
                {
                    row = next_row;
                    col = next_col;

                    antinodes.push((row, col));
                }
            }

            //     other
            // antenna
            (Ordering::Greater, Ordering::Less) => {
                // Top-right
                let (mut row, mut col) = *other;

                while let Some(next_row) = row.checked_sub(row_diff)
                    && let next_col = col + col_diff
                    && next_col < map.cols
                {
                    row = next_row;
                    col = next_col;

                    antinodes.push((row, col));
                }

                // Bottom-left
                let (mut row, mut col) = *antenna;

                while let next_row = row + row_diff
                    && next_row < map.rows
                    && let Some(next_col) = col.checked_sub(col_diff)
                {
                    row = next_row;
                    col = next_col;

                    antinodes.push((row, col));
                }
            }

            //     antenna
            // other
            (Ordering::Less, Ordering::Greater) => {
                // Top-right
                let (mut row, mut col) = *antenna;

                while let Some(next_row) = row.checked_sub(row_diff)
                    && let next_col = col + col_diff
                    && next_col < map.cols
                {
                    row = next_row;
                    col = next_col;

                    antinodes.push((row, col));
                }

                // Bottom-left
                let (mut row, mut col) = *other;

                while let next_row = row + row_diff
                    && next_row < map.rows
                    && let Some(next_col) = col.checked_sub(col_diff)
                {
                    row = next_row;
                    col = next_col;

                    antinodes.push((row, col));
                }
            }
        }

        antinodes
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "............
........0...
.....0......
.......0....
....0.......
......A.....
............
............
........A...
.........A..
............
............";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 14);
        }

        #[test]
        fn test_2() {
            let input = "T.........
...T......
.T........
..........
..........
..........
..........
..........
..........
..........";

            assert_eq!(part_2(input).unwrap(), 9);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 34);
        }
    }
}
