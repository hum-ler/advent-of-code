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

    use anyhow::{Context, Result, anyhow, bail};
    use pathfinding::prelude::{astar_bag, dijkstra};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let maze = input.parse::<Maze>()?;

        let start_pos = (maze.size - 2, 1);
        let end_pos = (1, maze.size - 2);

        dijkstra(
            &Node {
                pos: start_pos,
                facing: Direction::East,
            },
            |node| successors(node, &maze),
            |node| node.pos == end_pos,
        )
        .map(|(_, cost)| cost)
        .context("Cannot find best path")
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let maze = input.parse::<Maze>()?;

        let start_pos = (maze.size - 2, 1);
        let end_pos = (1, maze.size - 2);

        let Some((shortest_paths, _)) = astar_bag(
            &Node {
                pos: start_pos,
                facing: Direction::East,
            },
            |node| successors(node, &maze),
            |_| 0,
            |node| node.pos == end_pos,
        ) else {
            bail!("Cannot find all best paths");
        };

        Ok(shortest_paths
            .into_iter()
            .map(|nodes| {
                nodes
                    .into_iter()
                    .map(|node| node.pos)
                    .collect::<HashSet<_>>()
            })
            .fold(HashSet::new(), |acc, set| {
                acc.union(&set).copied().collect()
            })
            .len())
    }

    /// (row, col)
    type Pos = (usize, usize);

    #[derive(Clone, Copy, Eq, Hash, PartialEq)]
    enum Direction {
        North,
        East,
        South,
        West,
    }

    #[derive(Clone, Copy, Eq, Hash, PartialEq)]
    struct Node {
        pos: Pos,
        facing: Direction,
    }

    enum Tile {
        Path,
        Wall,
    }

    struct Maze {
        tiles: Vec<Vec<Tile>>,
        size: usize,
    }

    impl std::str::FromStr for Maze {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let tiles = s
                .lines()
                .map(|line| {
                    line.chars()
                        .map(|ch| match ch {
                            '.' | 'S' | 'E' => Ok(Tile::Path),
                            '#' => Ok(Tile::Wall),
                            _ => Err(anyhow!("Invalid tile: {}", ch)),
                        })
                        .collect::<Result<Vec<_>>>()
                })
                .collect::<Result<Vec<_>>>()?;

            let size = tiles.len();
            if size < 3 {
                bail!("Input is too small");
            }

            if !tiles.iter().all(|row| row.len() == size) {
                bail!("Input is not square");
            }

            Ok(Self { tiles, size })
        }
    }

    fn successors(node: &Node, maze: &Maze) -> Vec<(Node, u32)> {
        let Node {
            pos: (row, col),
            facing,
        } = *node;

        let mut successors = Vec::new();

        match facing {
            Direction::North => {
                if matches!(maze.tiles[row - 1][col], Tile::Path) {
                    successors.push((
                        Node {
                            pos: (row - 1, col),
                            ..*node
                        },
                        1,
                    ));
                }

                successors.push((
                    Node {
                        facing: Direction::West,
                        ..*node
                    },
                    1000,
                ));
                successors.push((
                    Node {
                        facing: Direction::East,
                        ..*node
                    },
                    1000,
                ));
            }
            Direction::East => {
                if matches!(maze.tiles[row][col + 1], Tile::Path) {
                    successors.push((
                        Node {
                            pos: (row, col + 1),
                            ..*node
                        },
                        1,
                    ));
                }

                successors.push((
                    Node {
                        facing: Direction::North,
                        ..*node
                    },
                    1000,
                ));
                successors.push((
                    Node {
                        facing: Direction::South,
                        ..*node
                    },
                    1000,
                ));
            }
            Direction::South => {
                if matches!(maze.tiles[row + 1][col], Tile::Path) {
                    successors.push((
                        Node {
                            pos: (row + 1, col),
                            ..*node
                        },
                        1,
                    ));
                }

                successors.push((
                    Node {
                        facing: Direction::West,
                        ..*node
                    },
                    1000,
                ));
                successors.push((
                    Node {
                        facing: Direction::East,
                        ..*node
                    },
                    1000,
                ));
            }
            Direction::West => {
                if matches!(maze.tiles[row][col - 1], Tile::Path) {
                    successors.push((
                        Node {
                            pos: (row, col - 1),
                            ..*node
                        },
                        1,
                    ));
                }

                successors.push((
                    Node {
                        facing: Direction::North,
                        ..*node
                    },
                    1000,
                ));
                successors.push((
                    Node {
                        facing: Direction::South,
                        ..*node
                    },
                    1000,
                ));
            }
        }

        successors
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT_A: &str = "###############
#.......#....E#
#.#.###.#.###.#
#.....#.#...#.#
#.###.#####.#.#
#.#.#.......#.#
#.#.#####.###.#
#...........#.#
###.#.#####.#.#
#...#.....#.#.#
#.#.#.###.#.#.#
#.....#...#.#.#
#.###.#.#.#.#.#
#S..#.....#...#
###############";

        const INPUT_B: &str = "#################
#...#...#...#..E#
#.#.#.#.#.#.#.#.#
#.#.#.#...#...#.#
#.#.#.#.###.#.#.#
#...#.#.#.....#.#
#.#.#.#.#.#####.#
#.#...#.#.#.....#
#.#.#####.#.###.#
#.#.#.......#...#
#.#.###.#####.###
#.#.#...#.....#.#
#.#.#.#####.###.#
#.#.#.........#.#
#.#.#.#########.#
#S#.............#
#################";

        #[test]
        fn example_1_a() {
            assert_eq!(part_1(INPUT_A).unwrap(), 7036);
        }

        #[test]
        fn example_1_b() {
            assert_eq!(part_1(INPUT_B).unwrap(), 11048);
        }

        #[test]
        fn example_2_a() {
            assert_eq!(part_2(INPUT_A).unwrap(), 45);
        }

        #[test]
        fn example_2_b() {
            assert_eq!(part_2(INPUT_B).unwrap(), 64);
        }
    }
}
