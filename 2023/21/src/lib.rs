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
        // Each garden plot is either reachable on an odd step or on an even step, depending on its
        // distance from S. We want all garden plots reachable within 64 steps i.e. <=64, even.

        reachable_garden_plots(input, 64).map(|t| t.0)
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        // See https://www.reddit.com/r/adventofcode/comments/18nevo3/2023_day_21_solutions.

        // The size of the input is 131 x 131. The starting position S is right at the centre of the
        // map (from 0: (65, 65)) and row 65 and column 65 are all obstacle-free i.e. there is a
        // direct line of access from S to the edge of the map. Note too that border rows and
        // columns are also all rock-free. In the example, only the border is rock-free.

        // 26501365 is a very particular number: 26501365 = 202300 x 131 + 65. This means that if
        // you are travelling in a straight line for 26501365 steps, say upwards from S, you would
        // reach the edge of the initial tile (taking 65 steps) and then enter and reach the
        // opposite edge of 202300 additional tiles (202300 x 131 steps).

        // We essentially have a diamond arrangement of tiles that can be separated into 2
        // categories:
        // (a) fully covered tiles (O - odd, E - even) (including initial tile containing S, which
        //     is odd because 26501365);
        // (b) partially covered tiles:
        //     (i) corner tile (C) - coverage is arrow-shaped; enter from centre of edge (step 0),
        //         then 130 steps towards opposite edge;
        //    (ii) diagonal tile (d) - enter from corner of tile (step 0) then 64 steps;
        //   (iii) diagonal tile (D) - enter from corner of tile (step 0) then 64 + 131 steps.

        // As mentioned in part 1, the parity is important to determine the reachable plots for each
        // fully covered tile. Here's the layout for the top-left of the diamond:
        //    dC
        //   dDE \
        //  dDEO |- 202299
        // dDEOE /
        // CEOES

        count_reachable_garden_plots_in_diamond(input)
    }

    /// (row, col)
    type Pos = (usize, usize);

    /// (row, col)
    type SignedPos = (i64, i64);

    fn unsigned_to_signed_pos(pos: Pos) -> Result<SignedPos> {
        let row = pos.0.try_into()?;
        let col = pos.1.try_into()?;

        Ok((row, col))
    }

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

    fn reachable_garden_plots(input: &str, max_steps: u32) -> Result<(usize, usize)> {
        let map = input.parse::<Map>()?;

        bfs_unbounded_reachable_garden_plots(&map, max_steps)
    }

    /// Counts the reachable garden plots on the same and different parity as `max_steps`.
    ///
    /// If `max_steps` is odd, returns (reachable_on_odd_step, reachable_on_even_step). If
    /// `max_steps` is even, returns (reachable_on_even_step, reachable_on_odd_step).
    fn bfs_unbounded_reachable_garden_plots(map: &Map, max_steps: u32) -> Result<(usize, usize)> {
        let start_pos = unsigned_to_signed_pos(map.start_pos)?;

        let mut odd_garden_plots = HashSet::new();
        let mut even_garden_plots = HashSet::new();
        let mut rocks = HashSet::new();
        let mut queue = VecDeque::from([(start_pos, 0)]);

        while let Some(((row, col), steps)) = queue.pop_front() {
            if steps > max_steps {
                break;
            }

            let (rel_row, rel_col) = abs_to_rel_pos((row, col), map.size);

            match map.tiles[rel_row][rel_col] {
                Tile::GardenPlot => {
                    if steps & 1 == 1 {
                        odd_garden_plots.insert((row, col));
                    } else {
                        even_garden_plots.insert((row, col));
                    }

                    if !odd_garden_plots.contains(&(row - 1, col))
                        && !even_garden_plots.contains(&(row - 1, col))
                        && !rocks.contains(&(row - 1, col))
                        && !queue.iter().any(|(pos, _)| *pos == (row - 1, col))
                    {
                        queue.push_back(((row - 1, col), steps + 1));
                    }

                    if !odd_garden_plots.contains(&(row, col + 1))
                        && !even_garden_plots.contains(&(row, col + 1))
                        && !rocks.contains(&(row, col + 1))
                        && !queue.iter().any(|(pos, _)| *pos == (row, col + 1))
                    {
                        queue.push_back(((row, col + 1), steps + 1));
                    }

                    if !odd_garden_plots.contains(&(row + 1, col))
                        && !even_garden_plots.contains(&(row + 1, col))
                        && !rocks.contains(&(row + 1, col))
                        && !queue.iter().any(|(pos, _)| *pos == (row + 1, col))
                    {
                        queue.push_back(((row + 1, col), steps + 1));
                    }

                    if !odd_garden_plots.contains(&(row, col - 1))
                        && !even_garden_plots.contains(&(row, col - 1))
                        && !rocks.contains(&(row, col - 1))
                        && !queue.iter().any(|(pos, _)| *pos == (row, col - 1))
                    {
                        queue.push_back(((row, col - 1), steps + 1));
                    }
                }
                Tile::Rock => {
                    rocks.insert((row, col));
                }
            }
        }

        if max_steps & 1 == 1 {
            Ok((odd_garden_plots.len(), even_garden_plots.len()))
        } else {
            Ok((even_garden_plots.len(), odd_garden_plots.len()))
        }
    }

    /// Converts an absolute coordinates [SignedPos] into a relative [Pos] that exists on a [Map] of
    /// the given `size`.
    fn abs_to_rel_pos(pos: SignedPos, map_size: usize) -> Pos {
        let (row, col) = pos;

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

    /// Counts the total reachable garden plots in 26501365 steps.
    fn count_reachable_garden_plots_in_diamond(input: &str) -> Result<usize> {
        let map = input.parse::<Map>()?;

        let (o, e) = bfs_bounded_reachable_garden_plots(&map, None, None)?;

        // C
        let (c_n, _) = bfs_bounded_reachable_garden_plots(&map, Some((130, 65)), Some(130))?;
        let (c_e, _) = bfs_bounded_reachable_garden_plots(&map, Some((65, 0)), Some(130))?;
        let (c_s, _) = bfs_bounded_reachable_garden_plots(&map, Some((0, 65)), Some(130))?;
        let (c_w, _) = bfs_bounded_reachable_garden_plots(&map, Some((65, 130)), Some(130))?;

        // d
        let (d_nw, _) = bfs_bounded_reachable_garden_plots(&map, Some((130, 130)), Some(64))?;
        let (d_ne, _) = bfs_bounded_reachable_garden_plots(&map, Some((130, 0)), Some(64))?;
        let (d_se, _) = bfs_bounded_reachable_garden_plots(&map, Some((0, 0)), Some(64))?;
        let (d_sw, _) = bfs_bounded_reachable_garden_plots(&map, Some((0, 130)), Some(64))?;

        // D
        let (dd_nw, _) = bfs_bounded_reachable_garden_plots(&map, Some((130, 130)), Some(195))?;
        let (dd_ne, _) = bfs_bounded_reachable_garden_plots(&map, Some((130, 0)), Some(195))?;
        let (dd_se, _) = bfs_bounded_reachable_garden_plots(&map, Some((0, 0)), Some(195))?;
        let (dd_sw, _) = bfs_bounded_reachable_garden_plots(&map, Some((0, 130)), Some(195))?;

        Ok(202300 * 202300 * e
            + 202299 * 202299 * o
            + c_n
            + c_e
            + c_s
            + c_w
            + 202300 * (d_nw + d_ne + d_se + d_sw)
            + 202299 * (dd_nw + dd_ne + dd_se + dd_sw))
    }

    /// Counts the reachable garden plots on the same and different parity as `max_steps`.
    ///
    /// If `max_steps` is Some odd number, returns (reachable_on_odd_step, reachable_on_even_step).
    /// If `max_steps` is Some even number, returns (reachable_on_even_step, reachable_on_odd_step).
    /// if `max_steps` is None, returns (reachable_on_odd_step, reachable_on_even_step).
    /// If `start_pos` is None, the function uses [Map::start_pos] from `map`.
    fn bfs_bounded_reachable_garden_plots(
        map: &Map,
        start_pos: Option<Pos>,
        max_steps: Option<u32>,
    ) -> Result<(usize, usize)> {
        let start_pos = start_pos.unwrap_or(map.start_pos);
        if start_pos.0 > map.size || start_pos.1 > map.size {
            bail!("Invalid start pos: {:?}", start_pos);
        }

        let mut odd_garden_plots = HashSet::new();
        let mut even_garden_plots = HashSet::new();
        let mut rocks = HashSet::new();
        let mut queue = VecDeque::from([(start_pos, 0)]);

        while let Some(((row, col), steps)) = queue.pop_front() {
            if max_steps.is_some_and(|max_steps| steps > max_steps) {
                break;
            }

            match map.tiles[row][col] {
                Tile::GardenPlot => {
                    if steps & 1 == 1 {
                        odd_garden_plots.insert((row, col));
                    } else {
                        even_garden_plots.insert((row, col));
                    }

                    if row > 0
                        && !odd_garden_plots.contains(&(row - 1, col))
                        && !even_garden_plots.contains(&(row - 1, col))
                        && !rocks.contains(&(row - 1, col))
                        && !queue.iter().any(|(pos, _)| *pos == (row - 1, col))
                    {
                        queue.push_back(((row - 1, col), steps + 1));
                    }

                    if col + 1 < map.size
                        && !odd_garden_plots.contains(&(row, col + 1))
                        && !even_garden_plots.contains(&(row, col + 1))
                        && !rocks.contains(&(row, col + 1))
                        && !queue.iter().any(|(pos, _)| *pos == (row, col + 1))
                    {
                        queue.push_back(((row, col + 1), steps + 1));
                    }

                    if row + 1 < map.size
                        && !odd_garden_plots.contains(&(row + 1, col))
                        && !even_garden_plots.contains(&(row + 1, col))
                        && !rocks.contains(&(row + 1, col))
                        && !queue.iter().any(|(pos, _)| *pos == (row + 1, col))
                    {
                        queue.push_back(((row + 1, col), steps + 1));
                    }

                    if col > 0
                        && !odd_garden_plots.contains(&(row, col - 1))
                        && !even_garden_plots.contains(&(row, col - 1))
                        && !rocks.contains(&(row, col - 1))
                        && !queue.iter().any(|(pos, _)| *pos == (row, col - 1))
                    {
                        queue.push_back(((row, col - 1), steps + 1));
                    }
                }
                Tile::Rock => {
                    rocks.insert((row, col));
                }
            }
        }

        if max_steps.is_none_or(|max_steps| max_steps & 1 == 1) {
            Ok((odd_garden_plots.len(), even_garden_plots.len()))
        } else {
            Ok((even_garden_plots.len(), odd_garden_plots.len()))
        }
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
            assert!(matches!(reachable_garden_plots(INPUT, 6), Ok((16, _))));
        }

        #[test]
        fn test_2() {
            assert_eq!(abs_to_rel_pos((0, 0), 11), (0, 0));
            assert_eq!(abs_to_rel_pos((5, 5), 11), (5, 5));
            assert_eq!(abs_to_rel_pos((10, 10), 11), (10, 10));
            assert_eq!(abs_to_rel_pos((-1, -1), 11), (10, 10));
            assert_eq!(abs_to_rel_pos((11, 11), 11), (0, 0));
            assert_eq!(abs_to_rel_pos((-11, -11), 11), (0, 0));
        }

        #[test]
        fn example_2_a() {
            assert!(matches!(reachable_garden_plots(INPUT, 10), Ok((50, _))));
            assert!(matches!(reachable_garden_plots(INPUT, 50), Ok((1594, _))));
            assert!(matches!(reachable_garden_plots(INPUT, 100), Ok((6536, _))));
        }

        #[test]
        #[ignore = "slow"]
        fn example_2_b() {
            assert!(matches!(
                reachable_garden_plots(INPUT, 500),
                Ok((167004, _))
            ));
            assert!(matches!(
                reachable_garden_plots(INPUT, 1000),
                Ok((668697, _))
            ));

            // This is too large entirely to use simulation.
            // assert!(matches!(
            //     reachable_garden_plots(INPUT, 5000),
            //     Ok((16733044, _))
            // ));
        }
    }
}
