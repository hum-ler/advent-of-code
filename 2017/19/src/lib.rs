use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::str::FromStr;

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<String> {
        let tubes = input.parse()?;

        trace_path(&tubes).map(|t| t.0)
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let tubes = input.parse()?;

        trace_path(&tubes).map(|t| t.1)
    }

    /// (row, col)
    type Pos = (usize, usize);

    struct Tubes {
        grid: Vec<Vec<char>>,
        start: Pos,
    }

    impl FromStr for Tubes {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let grid = s
                .lines()
                .map(|line| {
                    // The '@'s are a hack to workaround the editor's trim trailing whitespace
                    // setting.
                    line.trim_start_matches('@')
                        .trim_end_matches('@')
                        .chars()
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>();

            let Some(start_col) = grid
                .first()
                .and_then(|row| row.iter().position(|ch| *ch == '|'))
            else {
                return Err(anyhow!("Cannot find the start pos"));
            };

            Ok(Self {
                grid,
                start: (0, start_col),
            })
        }
    }

    #[derive(Clone, Copy, PartialEq)]
    enum Direction {
        Up,
        Right,
        Down,
        Left,
    }

    /// Traces the path of the line.
    ///
    /// Returns the letters in the order as they are encountered, and the number of steps taken
    /// along the path.
    fn trace_path(tubes: &Tubes) -> Result<(String, usize)> {
        let mut letters = String::new();
        let mut steps = 0;

        let mut direction = Direction::Down;
        let mut pos = tubes.start;
        loop {
            pos = next_pos(pos, direction);
            steps += 1;

            match tubes.grid[pos.0][pos.1] {
                '|' | '-' => {}
                '+' => direction = direction_from_split(pos, direction, &tubes.grid),
                ' ' => break,
                ch if ch.is_ascii_alphabetic() => letters.push(ch),
                ch => return Err(anyhow!("Invalid grid element: {}", ch)),
            }
        }

        Ok((letters, steps))
    }

    /// Derives the next [Pos] from the current pos and direction.
    fn next_pos(pos: Pos, direction: Direction) -> Pos {
        let (row, col) = pos;

        match direction {
            Direction::Up => (row - 1, col),
            Direction::Right => (row, col + 1),
            Direction::Down => (row + 1, col),
            Direction::Left => (row, col - 1),
        }
    }

    /// Derives the next [Direction] from a split at the current pos.
    fn direction_from_split(pos: Pos, direction: Direction, grid: &[Vec<char>]) -> Direction {
        let ((left_row, left_col), _) = split_left_right_pos(pos, direction);

        // We only need to check one side for an invalid continuation.
        match (grid[left_row][left_col], direction) {
            ('|', Direction::Up | Direction::Down)
            | ('-', Direction::Left | Direction::Right)
            | (' ', _) => turn_right(direction),
            _ => turn_left(direction),
        }
    }

    /// Derives the next [Pos]s from the current pos in the left and right directions.
    fn split_left_right_pos(pos: Pos, direction: Direction) -> (Pos, Pos) {
        let (row, col) = pos;

        match direction {
            Direction::Up => ((row, col - 1), (row, col + 1)),
            Direction::Right => ((row - 1, col), (row + 1, col)),
            Direction::Down => ((row, col + 1), (row, col - 1)),
            Direction::Left => ((row + 1, col), (row - 1, col)),
        }
    }

    fn turn_left(direction: Direction) -> Direction {
        match direction {
            Direction::Up => Direction::Left,
            Direction::Right => Direction::Up,
            Direction::Down => Direction::Right,
            Direction::Left => Direction::Down,
        }
    }

    fn turn_right(direction: Direction) -> Direction {
        match direction {
            Direction::Up => Direction::Right,
            Direction::Right => Direction::Down,
            Direction::Down => Direction::Left,
            Direction::Left => Direction::Up,
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            // The '@'s are a hack to workaround the editor's trim trailing whitespace setting.
            let input = r"@     |          @
@     |  +--+    @
@     A  |  C    @
@ F---|----E|--+ @
@     |  |  |  D @
@     +B-+  +--+ @";

            assert_eq!(part_1(input).unwrap(), "ABCDEF");
        }

        #[test]
        fn example_2() {
            let input = r"@     |          @
@     |  +--+    @
@     A  |  C    @
@ F---|----E|--+ @
@     |  |  |  D @
@     +B-+  +--+ @";

            assert_eq!(part_2(input).unwrap(), 38);
        }
    }
}
