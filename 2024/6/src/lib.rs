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

    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let lab = input.parse::<Lab>()?;

        let visited = find_visited(&lab);

        Ok(visited.len())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let lab = input.parse::<Lab>()?;

        let visited = find_visited(&lab);

        Ok(visited
            .into_iter()
            .filter(|pos| {
                let mut lab = lab.clone();
                lab.obstacles.insert(*pos);

                is_infinite_loop(&lab)
            })
            .count())
    }

    /// (row, col)
    type Pos = (usize, usize);

    #[derive(Clone, Copy, Eq, Hash, PartialEq)]
    enum Direction {
        Up,
        Right,
        Down,
        Left,
    }

    impl Direction {
        fn turn_right(&self) -> Self {
            match self {
                Self::Up => Self::Right,
                Self::Right => Self::Down,
                Self::Down => Self::Left,
                Self::Left => Self::Up,
            }
        }
    }

    #[derive(Clone, Copy, Eq, Hash, PartialEq)]
    struct Guard {
        pos: Pos,
        facing: Direction,
    }

    impl Guard {
        fn next_pos(&self, size: usize) -> Option<Pos> {
            let (row, col) = self.pos;

            match self.facing {
                Direction::Up if row > 0 => Some((row - 1, col)),
                Direction::Right if col + 1 < size => Some((row, col + 1)),
                Direction::Down if row + 1 < size => Some((row + 1, col)),
                Direction::Left if col > 0 => Some((row, col - 1)),
                _ => None,
            }
        }

        fn step_forward(&self, size: usize) -> Option<Self> {
            Some(Self {
                pos: self.next_pos(size)?,
                ..*self
            })
        }

        fn turn_right(&self) -> Self {
            Self {
                facing: self.facing.turn_right(),
                ..*self
            }
        }
    }

    #[derive(Clone)]
    struct Lab {
        obstacles: HashSet<Pos>,
        size: usize,
        guard: Guard,
    }

    impl std::str::FromStr for Lab {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let lines = s.lines().collect::<Vec<_>>();

            let size = lines.len();
            if size == 0 {
                bail!("Input is empty");
            }

            if !lines.iter().all(|line| line.chars().count() == size) {
                bail!("Input is not square");
            }

            let guard = std::cell::Cell::new(None);
            let guard_ref = &guard;

            let obstacles = lines
                .iter()
                .enumerate()
                .flat_map(|(row, line)| {
                    line.char_indices().filter_map(move |(col, ch)| match ch {
                        '.' => None,
                        '#' => Some(Ok((row, col))),

                        // Guard is only ever '^' in example and input.
                        '^' => {
                            guard_ref.set(Some(Guard {
                                pos: (row, col),
                                facing: Direction::Up,
                            }));

                            None
                        }

                        _ => Some(Err(anyhow!("Invalid tile: {}", ch))),
                    })
                })
                .collect::<Result<HashSet<_>>>()?;

            let Some(guard) = guard.take() else {
                bail!("Cannot find guard pos");
            };

            Ok(Self {
                obstacles,
                size,
                guard,
            })
        }
    }

    impl Lab {
        fn move_guard(&mut self) -> Option<Pos> {
            let pos = self.guard.next_pos(self.size)?;

            if self.obstacles.contains(&pos) {
                self.guard = self.guard.turn_right();
            } else {
                self.guard = self.guard.step_forward(self.size)?;
            }

            Some(self.guard.pos)
        }
    }

    fn find_visited(lab: &Lab) -> HashSet<Pos> {
        let mut lab = lab.to_owned();

        let mut visited = HashSet::new();
        visited.insert(lab.guard.pos);

        while let Some(pos) = lab.move_guard() {
            visited.insert(pos);
        }

        visited
    }

    fn is_infinite_loop(lab: &Lab) -> bool {
        let mut lab = lab.to_owned();

        let mut visited = HashSet::new();
        visited.insert(lab.guard);

        while lab.move_guard().is_some() {
            if !visited.insert(lab.guard) {
                return true;
            }
        }

        false
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "....#.....
.........#
..........
..#.......
.......#..
..........
.#..^.....
........#.
#.........
......#...";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 41);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 6);
        }
    }
}
