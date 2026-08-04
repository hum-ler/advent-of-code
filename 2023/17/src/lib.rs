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
    use pathfinding::directed::dijkstra::dijkstra;

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let city = input.parse::<City>()?;

        let start = Node {
            pos: (0, 0),
            direction: None,
            consecutive_steps_in_same_direction: None,
        };

        dijkstra(
            &start,
            |node| successors_crucible(node, &city),
            |node| node.pos == (city.size - 1, city.size - 1),
        )
        .map(|t| t.1)
        .context("Cannot find min heat loss")
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let city = input.parse::<City>()?;

        let start = Node {
            pos: (0, 0),
            direction: None,
            consecutive_steps_in_same_direction: None,
        };

        dijkstra(
            &start,
            |node| successors_ultra_crucible(node, &city),
            |node| node.pos == (city.size - 1, city.size - 1),
        )
        .map(|t| t.1)
        .context("Cannot find min heat loss")
    }

    /// (row, col)
    type Pos = (usize, usize);

    struct City {
        blocks: Vec<Vec<u32>>,
        size: usize,
    }

    impl std::str::FromStr for City {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some(blocks) = s
                .lines()
                .map(|line| {
                    line.chars()
                        .map(|ch| ch.to_digit(10))
                        .collect::<Option<Vec<_>>>()
                })
                .collect::<Option<Vec<_>>>()
            else {
                bail!("Cannot parse input into blocks");
            };

            let size = blocks.len();
            if size == 0 {
                bail!("Input is empty");
            }

            if !blocks.iter().all(|row| row.len() == size) {
                bail!("Input is not square");
            }

            Ok(Self { blocks, size })
        }
    }

    #[derive(Clone, Copy, Eq, Hash, PartialEq)]
    enum Direction {
        Up,
        Right,
        Down,
        Left,
    }

    #[derive(Clone, Copy, Eq, Hash, PartialEq)]
    struct Node {
        pos: Pos,
        direction: Option<Direction>,
        consecutive_steps_in_same_direction: Option<u8>,
    }

    fn successors_crucible(node: &Node, city: &City) -> Vec<(Node, u32)> {
        let Node {
            pos: (row, col),
            direction,
            consecutive_steps_in_same_direction,
        } = *node;

        let mut successors = Vec::new();

        if row > 0
            && direction.is_none_or(|direction| direction != Direction::Down)
            && !(direction == Some(Direction::Up) && consecutive_steps_in_same_direction == Some(3))
        {
            let consecutive_steps_in_same_direction = if direction == Some(Direction::Up) {
                consecutive_steps_in_same_direction.map(|d| d + 1)
            } else {
                Some(1)
            };

            successors.push((
                Node {
                    pos: (row - 1, col),
                    direction: Some(Direction::Up),
                    consecutive_steps_in_same_direction,
                },
                city.blocks[row - 1][col],
            ));
        }

        if col + 1 < city.size
            && direction.is_none_or(|direction| direction != Direction::Left)
            && !(direction == Some(Direction::Right)
                && consecutive_steps_in_same_direction == Some(3))
        {
            let consecutive_steps_in_same_direction = if direction == Some(Direction::Right) {
                consecutive_steps_in_same_direction.map(|d| d + 1)
            } else {
                Some(1)
            };

            successors.push((
                Node {
                    pos: (row, col + 1),
                    direction: Some(Direction::Right),
                    consecutive_steps_in_same_direction,
                },
                city.blocks[row][col + 1],
            ));
        }

        if row + 1 < city.size
            && direction.is_none_or(|direction| direction != Direction::Up)
            && !(direction == Some(Direction::Down)
                && consecutive_steps_in_same_direction == Some(3))
        {
            let consecutive_steps_in_same_direction = if direction == Some(Direction::Down) {
                consecutive_steps_in_same_direction.map(|d| d + 1)
            } else {
                Some(1)
            };

            successors.push((
                Node {
                    pos: (row + 1, col),
                    direction: Some(Direction::Down),
                    consecutive_steps_in_same_direction,
                },
                city.blocks[row + 1][col],
            ));
        }

        if col > 0
            && direction.is_none_or(|direction| direction != Direction::Right)
            && !(direction == Some(Direction::Left)
                && consecutive_steps_in_same_direction == Some(3))
        {
            let consecutive_steps_in_same_direction = if direction == Some(Direction::Left) {
                consecutive_steps_in_same_direction.map(|d| d + 1)
            } else {
                Some(1)
            };

            successors.push((
                Node {
                    pos: (row, col - 1),
                    direction: Some(Direction::Left),
                    consecutive_steps_in_same_direction,
                },
                city.blocks[row][col - 1],
            ));
        }

        successors
    }

    fn successors_ultra_crucible(node: &Node, city: &City) -> Vec<(Node, u32)> {
        let Node {
            pos: (row, col),
            direction,
            consecutive_steps_in_same_direction,
        } = *node;

        let mut successors = Vec::new();

        if consecutive_steps_in_same_direction.is_some_and(|d| d < 4) {
            match direction {
                Some(Direction::Up) if row > 0 => {
                    successors.push((
                        Node {
                            pos: (row - 1, col),
                            direction,
                            consecutive_steps_in_same_direction:
                                consecutive_steps_in_same_direction.map(|d| d + 1),
                        },
                        city.blocks[row - 1][col],
                    ));
                }
                Some(Direction::Right) if col + 1 < city.size => {
                    successors.push((
                        Node {
                            pos: (row, col + 1),
                            direction,
                            consecutive_steps_in_same_direction:
                                consecutive_steps_in_same_direction.map(|d| d + 1),
                        },
                        city.blocks[row][col + 1],
                    ));
                }
                Some(Direction::Down) if row + 1 < city.size => {
                    successors.push((
                        Node {
                            pos: (row + 1, col),
                            direction,
                            consecutive_steps_in_same_direction:
                                consecutive_steps_in_same_direction.map(|d| d + 1),
                        },
                        city.blocks[row + 1][col],
                    ));
                }
                Some(Direction::Left) if col > 0 => {
                    successors.push((
                        Node {
                            pos: (row, col - 1),
                            direction,
                            consecutive_steps_in_same_direction:
                                consecutive_steps_in_same_direction.map(|d| d + 1),
                        },
                        city.blocks[row][col - 1],
                    ));
                }
                _ => {}
            }
        }

        if consecutive_steps_in_same_direction.is_none_or(|d| d >= 4) {
            if row > 0
                && direction != Some(Direction::Down)
                && !(direction == Some(Direction::Up)
                    && consecutive_steps_in_same_direction == Some(10))
            {
                let consecutive_steps_in_same_direction = if direction == Some(Direction::Up) {
                    consecutive_steps_in_same_direction.map(|d| d + 1)
                } else {
                    Some(1)
                };

                successors.push((
                    Node {
                        pos: (row - 1, col),
                        direction: Some(Direction::Up),
                        consecutive_steps_in_same_direction,
                    },
                    city.blocks[row - 1][col],
                ));
            }

            if col + 1 < city.size
                && direction != Some(Direction::Left)
                && !(direction == Some(Direction::Right)
                    && consecutive_steps_in_same_direction == Some(10))
            {
                let consecutive_steps_in_same_direction = if direction == Some(Direction::Right) {
                    consecutive_steps_in_same_direction.map(|d| d + 1)
                } else {
                    Some(1)
                };

                successors.push((
                    Node {
                        pos: (row, col + 1),
                        direction: Some(Direction::Right),
                        consecutive_steps_in_same_direction,
                    },
                    city.blocks[row][col + 1],
                ));
            }

            if row + 1 < city.size
                && direction != Some(Direction::Up)
                && !(direction == Some(Direction::Down)
                    && consecutive_steps_in_same_direction == Some(10))
            {
                let consecutive_steps_in_same_direction = if direction == Some(Direction::Down) {
                    consecutive_steps_in_same_direction.map(|d| d + 1)
                } else {
                    Some(1)
                };

                successors.push((
                    Node {
                        pos: (row + 1, col),
                        direction: Some(Direction::Down),
                        consecutive_steps_in_same_direction,
                    },
                    city.blocks[row + 1][col],
                ));
            }

            if col > 0
                && direction != Some(Direction::Right)
                && !(direction == Some(Direction::Left)
                    && consecutive_steps_in_same_direction == Some(10))
            {
                let consecutive_steps_in_same_direction = if direction == Some(Direction::Left) {
                    consecutive_steps_in_same_direction.map(|d| d + 1)
                } else {
                    Some(1)
                };

                successors.push((
                    Node {
                        pos: (row, col - 1),
                        direction: Some(Direction::Left),
                        consecutive_steps_in_same_direction,
                    },
                    city.blocks[row][col - 1],
                ));
            }
        }

        successors
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "2413432311323
3215453535623
3255245654254
3446585845452
4546657867536
1438598798454
4457876987766
3637877979653
4654967986887
4564679986453
1224686865563
2546548887735
4322674655533";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 102);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 94);
        }
    }
}
