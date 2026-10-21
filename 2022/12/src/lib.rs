use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Context, Result, bail};
    use pathfinding::prelude::bfs;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let area = input.parse::<Area>()?;

        let Some(shortest_path) = bfs(
            &area.start,
            |node| ascend_successors(node, &area),
            |node| node == &area.end,
        ) else {
            bail!("Cannot find shortest path")
        };

        shortest_path
            .len()
            .checked_sub(1)
            .context("Invalid shortest path")
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let area = input.parse::<Area>()?;

        let Some(shortest_path) = bfs(
            &area.end,
            |node| descend_successors(node, &area),
            |node| is_lowest_elevation(node, &area),
        ) else {
            bail!("Cannot find shortest path")
        };

        shortest_path
            .len()
            .checked_sub(1)
            .context("Invalid shortest path")
    }

    /// (row, col)
    type Pos = (usize, usize);

    struct Area {
        heights: Vec<Vec<u8>>,
        rows: usize,
        cols: usize,
        start: Pos,
        end: Pos,
    }

    impl std::str::FromStr for Area {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            if !s.is_ascii() {
                bail!("Input is not ASCII");
            }

            let lines = s.lines().collect::<Vec<_>>();
            let rows = lines.len();
            let Some(cols) = lines.first().map(|line| line.len()) else {
                bail!("Cannot get cols from first line");
            };
            if rows == 0 || cols == 0 {
                bail!("Cannot get dimensions for the area");
            }

            let mut start = None;
            let mut end = None;

            let heights = lines
                .into_iter()
                .enumerate()
                .map(|(row, line)| {
                    line.bytes()
                        .enumerate()
                        .map(|(col, byte)| match byte {
                            b'S' => {
                                start = Some((row, col));

                                0
                            }
                            b'E' => {
                                end = Some((row, col));

                                b'z' - b'a'
                            }
                            _ => byte - b'a',
                        })
                        .collect()
                })
                .collect();

            let Some(start) = start else {
                bail!("Cannot find start");
            };
            let Some(end) = end else {
                bail!("Cannot find end");
            };

            Ok(Self {
                heights,
                rows,
                cols,
                start,
                end,
            })
        }
    }

    fn ascend_successors(node: &Pos, area: &Area) -> Vec<Pos> {
        let (row, col) = *node;
        if row >= area.rows || col >= area.cols {
            unreachable!("Node is out of bound");
        }

        let mut successors = Vec::new();

        // N
        if row > 0 && area.heights[row - 1][col] <= area.heights[row][col] + 1 {
            successors.push((row - 1, col));
        }

        // E
        if col < area.cols - 1 && area.heights[row][col + 1] <= area.heights[row][col] + 1 {
            successors.push((row, col + 1));
        }

        // S
        if row < area.rows - 1 && area.heights[row + 1][col] <= area.heights[row][col] + 1 {
            successors.push((row + 1, col));
        }

        // W
        if col > 0 && area.heights[row][col - 1] <= area.heights[row][col] + 1 {
            successors.push((row, col - 1));
        }

        successors
    }

    fn descend_successors(node: &Pos, area: &Area) -> Vec<Pos> {
        let (row, col) = *node;
        if row >= area.rows || col >= area.cols {
            unreachable!("Node is out of bound");
        }

        let height = area.heights[row][col];
        if height == 0 {
            unreachable!("Lowest elevation already reached");
        }

        let mut successors = Vec::new();

        // N
        if row > 0 && area.heights[row - 1][col] >= height - 1 {
            successors.push((row - 1, col));
        }

        // E
        if col < area.cols - 1 && area.heights[row][col + 1] >= height - 1 {
            successors.push((row, col + 1));
        }

        // S
        if row < area.rows - 1 && area.heights[row + 1][col] >= height - 1 {
            successors.push((row + 1, col));
        }

        // W
        if col > 0 && area.heights[row][col - 1] >= height - 1 {
            successors.push((row, col - 1));
        }

        successors
    }

    fn is_lowest_elevation(node: &Pos, area: &Area) -> bool {
        let (row, col) = *node;
        if row >= area.rows || col >= area.cols {
            unreachable!("Node is out of bound");
        }

        area.heights[row][col] == 0
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"Sabqponm
abcryxxl
accszExk
acctuvwj
abdefghi";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 31);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 29);
        }
    }
}
