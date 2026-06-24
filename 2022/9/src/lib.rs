use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{collections::HashSet, str::FromStr};

    use anyhow::{Context, Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let directions = parse_input_into_directions(input)?;

        let mut rope = Rope::try_new(2)?;

        directions
            .into_iter()
            .try_for_each(|direction| rope.move_string(direction))?;

        Ok(rope.tail_coverage.len())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let directions = parse_input_into_directions(input)?;

        let mut rope = Rope::try_new(10)?;

        directions
            .into_iter()
            .try_for_each(|direction| rope.move_string(direction))?;

        Ok(rope.tail_coverage.len())
    }

    /// (x, y)
    type Pos = (i32, i32);

    #[derive(Clone, Copy)]
    enum Direction {
        Up,
        Right,
        Down,
        Left,
    }

    impl FromStr for Direction {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::prelude::v1::Result<Self, Self::Err> {
            match s {
                "U" => Ok(Self::Up),
                "R" => Ok(Self::Right),
                "D" => Ok(Self::Down),
                "L" => Ok(Self::Left),
                _ => Err(anyhow!("Invalid direction: {}", s)),
            }
        }
    }

    /// Represents a [Rope] with a specific number of knots.
    struct Rope {
        /// The absolute [Pos]s of each knot in the [Rope].
        knots: Vec<Pos>,

        /// The set of all [Pos]s that has been reached by the tail of the [Rope].
        tail_coverage: HashSet<Pos>,
    }

    impl Rope {
        /// Creates a new [Rope] with its total length given in knots.
        ///
        /// For example, if knots = 2, then the rope will be just the head and the tail.
        fn try_new(knots: usize) -> Result<Self> {
            if knots < 2 {
                bail!("Rope must contain at least 2 knots");
            }

            Ok(Self {
                knots: vec![(0, 0); knots],
                tail_coverage: HashSet::from([(0, 0)]),
            })
        }

        /// Moves the [Rope] in the given [Direction].
        fn move_string(&mut self, direction: Direction) -> Result<()> {
            // Create a new Vec to store the new knot positions.
            let mut knots = self.knots.clone();

            // Move the head.
            knots[0] = Self::move_head(self.knots[0], direction);

            // Move trailing knots one by one.
            for index in 1..knots.len() {
                knots[index] = Self::move_trailing_knot(self.knots[index], knots[index - 1])?;

                // If this knot is not moving, all trailing knots will also not be moving.
                if knots[index] == self.knots[index] {
                    break;
                }
            }

            // Stamp the tail and update knot positions.
            self.tail_coverage
                .insert(knots.last().copied().context("Cannot extract tail")?);
            self.knots = knots;

            Ok(())
        }

        /// Moves the head of the [Rope] in the given [Direction].
        fn move_head(head_pos: Pos, direction: Direction) -> Pos {
            let (x, y) = head_pos;

            match direction {
                Direction::Up => (x, y - 1),
                Direction::Right => (x + 1, y),
                Direction::Down => (x, y + 1),
                Direction::Left => (x - 1, y),
            }
        }

        /// Moves a trailing knot to follow a leading knot.
        fn move_trailing_knot(trailing_knot_pos: Pos, leading_knot_pos: Pos) -> Result<Pos> {
            // There are 25 possible relative positions for the leading knot, when we take the delta
            // between the coordinate values of the 2 knots:
            //
            //  (-2, -2)   | (-1, -2)   | ( 0, -2)   | ( 1, -2)   | ( 2, -2)
            // ------------+------------+------------+------------+------------
            //  (-2, -1)   | (-1, -1) * | ( 0, -1) * | ( 1, -1) * | ( 2, -1)
            // ------------+------------+------------+------------+------------
            //  (-2,  0)   | (-1,  0) * | ( 0,  0) * | ( 1,  0) * | ( 2,  0)
            // ------------+------------+------------+------------+------------
            //  (-2,  1)   | (-1,  1) * | ( 0,  1) * | ( 1,  1) * | ( 2,  1)
            // ------------+------------+------------+------------+------------
            //  (-2,  2)   | (-1,  2)   | ( 0,  2)   | ( 1,  2)   | ( 2,  2)
            //
            // Note that the 9 positions near the centre (marked *) results in no movement for the
            // trailing knot.

            let (x, y) = trailing_knot_pos;

            match (leading_knot_pos.0 - x, leading_knot_pos.1 - y) {
                (0, -2) => Ok((x, y - 1)),
                (1, -2) | (2, -2) | (2, -1) => Ok((x + 1, y - 1)),
                (2, 0) => Ok((x + 1, y)),
                (2, 1) | (2, 2) | (1, 2) => Ok((x + 1, y + 1)),
                (0, 2) => Ok((x, y + 1)),
                (-1, 2) | (-2, 2) | (-2, 1) => Ok((x - 1, y + 1)),
                (-2, 0) => Ok((x - 1, y)),
                (-2, -1) | (-2, -2) | (-1, -2) => Ok((x - 1, y - 1)),
                (0, 0)
                | (0, -1)
                | (1, -1)
                | (1, 0)
                | (1, 1)
                | (0, 1)
                | (-1, 1)
                | (-1, 0)
                | (-1, -1) => Ok(trailing_knot_pos),
                _ => unreachable!(
                    "Invalid delta: ({}, {})",
                    leading_knot_pos.0 - x,
                    leading_knot_pos.1 - y
                ),
            }
        }
    }

    /// Parses the input into a series of single-step [Direction]al changes.
    fn parse_input_into_directions(input: &str) -> Result<Vec<Direction>> {
        Ok(input
            .lines()
            .map(|line| {
                let Some((direction, magnitude)) = line.split_once(' ') else {
                    bail!("Cannot split input into direction and magnitude: {}", line);
                };

                let direction = direction.parse::<Direction>()?;

                let magnitude = magnitude.parse()?;

                Ok(vec![direction; magnitude])
            })
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .flatten()
            .collect())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"R 4
U 4
L 3
D 1
R 4
D 1
L 5
R 2";

            assert_eq!(part_1(input).unwrap(), 13);
        }

        #[test]
        fn example_2_a() {
            let input = r"R 4
U 4
L 3
D 1
R 4
D 1
L 5
R 2";

            assert_eq!(part_2(input).unwrap(), 1);
        }

        #[test]
        fn example_2_b() {
            let input = r"R 5
U 8
L 8
D 3
R 17
D 10
L 25
U 20";

            assert_eq!(part_2(input).unwrap(), 36);
        }
    }
}
