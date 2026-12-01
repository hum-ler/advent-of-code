use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::VecDeque;

    use anyhow::{Context, Result, bail};
    use pathfinding::prelude::{astar, bfs};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let maps = parse_input_into_maps(input)?;

        maps.into_iter()
            .map(|region| {
                region
                    .into_iter()
                    .map(|map| map_shortest_path(&map))
                    .sum::<Option<usize>>()
            })
            .product::<Option<_>>()
            .context("Cannot find all shortest paths")
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let mut maps = parse_input_into_maps(input)?;

        maps.iter_mut()
            .for_each(|region| region.iter_mut().for_each(|map| map.precompute_heuristic()));

        maps.into_iter()
            .map(|region| region_shortest_path(&region))
            .product::<Option<_>>()
            .context("Cannot find all shortest paths")
    }

    /// (row, col)
    type Pos = (usize, usize);

    struct Map {
        grid: Vec<Vec<char>>,
        robot: Pos,
        shelter: Pos,
        heuristic: Vec<Vec<Option<usize>>>,
    }

    impl TryFrom<Vec<Vec<char>>> for Map {
        type Error = anyhow::Error;

        fn try_from(value: Vec<Vec<char>>) -> std::result::Result<Self, Self::Error> {
            let mut grid = value;

            let Some(robot) = grid.iter().enumerate().find_map(|(row, chs)| {
                chs.iter()
                    .enumerate()
                    .find_map(|(col, ch)| (*ch == '@').then_some((row, col)))
            }) else {
                bail!("Cannot find robot");
            };

            let Some(shelter) = grid.iter().enumerate().find_map(|(row, chs)| {
                chs.iter()
                    .enumerate()
                    .find_map(|(col, ch)| (*ch == 'S').then_some((row, col)))
            }) else {
                bail!("Cannot find shelter");
            };

            if let Some(ch) = grid.get_mut(robot.0).and_then(|chs| chs.get_mut(robot.1)) {
                *ch = '.';
            } else {
                bail!("Cannot overwrite robot pos");
            }

            if let Some(ch) = grid
                .get_mut(shelter.0)
                .and_then(|chs| chs.get_mut(shelter.1))
            {
                *ch = '.';
            } else {
                bail!("Cannot overwrite shelter pos");
            }

            Ok(Self {
                grid,
                robot,
                shelter,
                heuristic: Default::default(),
            })
        }
    }

    impl Map {
        fn precompute_heuristic(&mut self) {
            let rows = self.grid.len();
            let cols = self.grid.first().map_or(0, Vec::len);
            self.heuristic = vec![vec![None; cols]; rows];

            let mut queue = VecDeque::from([(self.shelter, 0)]);

            while let Some(((row, col), steps)) = queue.pop_front() {
                if self.heuristic[row][col].is_some() {
                    continue;
                };

                self.heuristic[row][col] = Some(steps);

                for (row, col) in [
                    (row - 1, col),
                    (row, col + 1),
                    (row + 1, col),
                    (row, col - 1),
                ] {
                    if self.grid[row][col] == '.' {
                        queue.push_back(((row, col), steps + 1));
                    }
                }
            }
        }
    }

    fn parse_input_into_maps(input: &str) -> Result<Vec<Vec<Map>>> {
        input
            .split_terminator("\n\n")
            .map(parse_region_into_maps)
            .collect()
    }

    fn parse_region_into_maps(region: &str) -> Result<Vec<Map>> {
        let vertical_walls = find_vertical_walls(region)?;

        let lines = region.lines().collect::<Vec<_>>();

        let char_arrays = vertical_walls
            .array_windows()
            .map(|[left, right]| {
                lines
                    .iter()
                    .map(|line| {
                        line.chars()
                            .skip(*left)
                            .take(right - left + 1)
                            .collect::<Vec<_>>()
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();

        char_arrays.into_iter().map(Map::try_from).collect()
    }

    fn find_vertical_walls(region: &str) -> Result<Vec<usize>> {
        let char_arrays = region
            .lines()
            .map(|line| line.chars().collect::<Vec<_>>())
            .collect::<Vec<_>>();

        let len = char_arrays.first().map_or(0, Vec::len);
        if len == 0 {
            bail!("Invalid region: {}", region);
        }

        if !char_arrays.iter().all(|row| row.len() == len) {
            bail!("Region is not rectangular");
        }

        Ok((0..len)
            .filter(|col| {
                char_arrays
                    .iter()
                    .all(|chs| chs.get(*col).is_some_and(|ch| *ch == '#'))
            })
            .collect())
    }

    fn map_shortest_path(map: &Map) -> Option<usize> {
        bfs(
            &map.robot,
            |node| map_successors(node, &map.grid),
            |node| node == &map.shelter,
        )
        .and_then(|v| v.len().checked_sub(1))
    }

    fn map_successors(node: &Pos, grid: &[Vec<char>]) -> Vec<Pos> {
        let (row, col) = *node;

        [
            (row - 1, col),
            (row, col + 1),
            (row + 1, col),
            (row, col - 1),
        ]
        .into_iter()
        .filter(|&(row, col)| grid[row][col] == '.')
        .collect()
    }

    fn region_shortest_path(region: &[Map]) -> Option<usize> {
        let start = region.iter().map(|map| map.robot).collect::<Vec<_>>();
        let end = region.iter().map(|map| map.shelter).collect::<Vec<_>>();

        astar(
            &start,
            |node| region_successors(node, region),
            |node| heuristic(node, region),
            |node| node == &end,
        )
        .map(|t| t.1)
    }

    fn region_successors(node: &[Pos], region: &[Map]) -> Vec<(Vec<Pos>, usize)> {
        vec![
            (
                node.iter()
                    .enumerate()
                    .map(|(index, pos)| constrained_move_up(*pos, &region[index]))
                    .collect::<Vec<_>>(),
                1,
            ),
            (
                node.iter()
                    .enumerate()
                    .map(|(index, pos)| constrained_move_right(*pos, &region[index]))
                    .collect::<Vec<_>>(),
                1,
            ),
            (
                node.iter()
                    .enumerate()
                    .map(|(index, pos)| constrained_move_down(*pos, &region[index]))
                    .collect::<Vec<_>>(),
                1,
            ),
            (
                node.iter()
                    .enumerate()
                    .map(|(index, pos)| constrained_move_left(*pos, &region[index]))
                    .collect::<Vec<_>>(),
                1,
            ),
        ]
    }

    fn constrained_move_up(pos: Pos, map: &Map) -> Pos {
        let (row, col) = pos;

        if map.grid[row - 1][col] == '.' {
            (row - 1, col)
        } else {
            (row, col)
        }
    }

    fn constrained_move_right(pos: Pos, map: &Map) -> Pos {
        let (row, col) = pos;

        if map.grid[row][col + 1] == '.' {
            (row, col + 1)
        } else {
            (row, col)
        }
    }

    fn constrained_move_down(pos: Pos, map: &Map) -> Pos {
        let (row, col) = pos;

        if map.grid[row + 1][col] == '.' {
            (row + 1, col)
        } else {
            (row, col)
        }
    }

    fn constrained_move_left(pos: Pos, map: &Map) -> Pos {
        let (row, col) = pos;

        if map.grid[row][col - 1] == '.' {
            (row, col - 1)
        } else {
            (row, col)
        }
    }

    fn heuristic(node: &[Pos], region: &[Map]) -> usize {
        node.iter()
            .enumerate()
            .map(|(index, pos)| region[index].heuristic[pos.0][pos.1].unwrap_or_default())
            .max()
            .unwrap_or_default()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 48384);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 11424);
        }
    }
}
