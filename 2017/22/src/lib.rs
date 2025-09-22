use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::{HashMap, HashSet};

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let (mut virus_pos, mut infected) = parse_input_into_infected(input)?;

        let mut direction = Direction::Up;
        let mut infections = 0;

        for _ in 0..10000 {
            if infected.contains(&virus_pos) {
                direction = direction.turn_right();
                infected.remove(&virus_pos);
            } else {
                direction = direction.turn_left();
                infected.insert(virus_pos);
                infections += 1;
            }
            virus_pos = direction.traverse(virus_pos);
        }

        Ok(infections)
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let (mut virus_pos, mut nodes) = parse_input_into_nodes(input)?;

        let mut direction = Direction::Up;
        let mut infections = 0;

        for _ in 0..10000000 {
            let entry = nodes.entry(virus_pos).or_default();
            match *entry {
                Node::Clean => {
                    direction = direction.turn_left();
                    *entry = Node::Weakened;
                }
                Node::Weakened => {
                    *entry = Node::Infected;
                    infections += 1;
                }
                Node::Infected => {
                    direction = direction.turn_right();
                    *entry = Node::Flagged;
                }
                Node::Flagged => {
                    direction = direction.reverse();
                    *entry = Node::Clean;
                }
            }
            virus_pos = direction.traverse(virus_pos);
        }

        Ok(infections)
    }

    /// (row, col)
    type Pos = (i32, i32);

    fn parse_input_into_infected(input: &str) -> Result<(Pos, HashSet<Pos>)> {
        let centre = (input.lines().count() / 2) as i32;
        let virus_pos = (centre, centre);

        let infected = input
            .lines()
            .enumerate()
            .flat_map(|(row, line)| {
                line.char_indices().filter_map(move |(col, ch)| match ch {
                    '#' => Some(Ok((row as i32, col as i32))),
                    '.' => None,
                    _ => Some(Err(anyhow!("Invalid node: {}", ch))),
                })
            })
            .collect::<Result<HashSet<_>>>()?;

        Ok((virus_pos, infected))
    }

    fn parse_input_into_nodes(input: &str) -> Result<(Pos, HashMap<Pos, Node>)> {
        let centre = (input.lines().count() / 2) as i32;
        let virus_pos = (centre, centre);

        let nodes = input
            .lines()
            .enumerate()
            .flat_map(|(row, line)| {
                line.char_indices().map(move |(col, ch)| match ch {
                    '#' => Ok(((row as i32, col as i32), Node::Infected)),
                    '.' => Ok(((row as i32, col as i32), Node::Clean)),
                    _ => Err(anyhow!("Invalid node: {}", ch)),
                })
            })
            .collect::<Result<HashMap<_, _>>>()?;

        Ok((virus_pos, nodes))
    }

    enum Direction {
        Up,
        Right,
        Down,
        Left,
    }

    impl Direction {
        /// Traverses one step in the [Direction] from the given [Pos].
        fn traverse(&self, pos: Pos) -> Pos {
            match self {
                &Self::Up => (pos.0 - 1, pos.1),
                Self::Right => (pos.0, pos.1 + 1),
                Self::Down => (pos.0 + 1, pos.1),
                Self::Left => (pos.0, pos.1 - 1),
            }
        }

        fn turn_left(self) -> Self {
            match self {
                Self::Up => Self::Left,
                Self::Right => Self::Up,
                Self::Down => Self::Right,
                Self::Left => Self::Down,
            }
        }

        fn turn_right(self) -> Self {
            match self {
                Self::Up => Self::Right,
                Self::Right => Self::Down,
                Self::Down => Self::Left,
                Self::Left => Self::Up,
            }
        }

        fn reverse(self) -> Self {
            match self {
                Self::Up => Self::Down,
                Self::Right => Self::Left,
                Self::Down => Self::Up,
                Self::Left => Self::Right,
            }
        }
    }

    #[derive(Default)]
    enum Node {
        #[default]
        Clean,
        Weakened,
        Infected,
        Flagged,
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"..#
#..
...";

            assert_eq!(part_1(input).unwrap(), 5587);
        }

        #[test]
        fn example_2() {
            let input = r"..#
#..
...";

            assert_eq!(part_2(input).unwrap(), 2511944);
        }
    }
}
