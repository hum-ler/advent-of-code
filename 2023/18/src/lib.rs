use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<u64> {
        // We can use the [showlace formula](https://en.wikipedia.org/wiki/Shoelace_formula) with
        // modification so that the entire cubic unit is counted:
        //       exterior
        //            +----+----+---
        //            |1/4 | 1/4|
        //            +----+ ← (x, y)
        //            |1/4   interior
        //            +---------+--
        //            |         |
        //            |
        // If we regard the position (x, y) as a point rather than a cube, the shoelace formula will
        // get us the interior area, which excludes the "overhang" for cubes along the boundary. For
        // that, we add:
        //  i. 1/4 * 2 * the perimeter of the polygon;
        // ii. 1/4 * 4 for the 4 "corners" of the polygon that are not cancelled out by the 90° and
        //     270° turns.

        let instructions = input
            .lines()
            .map(Instruction::try_from)
            .collect::<Result<Vec<_>>>()?;

        Ok(lagoon_size(&instructions))
    }

    pub(super) fn part_2(input: &str) -> Result<u64> {
        let instructions = input
            .lines()
            .map(|line| Instruction::try_from(line).and_then(Instruction::try_convert_from_colour))
            .collect::<Result<Vec<_>>>()?;

        Ok(lagoon_size(&instructions))
    }

    /// (x, y)
    type Pos = (i64, i64);

    enum Direction {
        Up,
        Right,
        Down,
        Left,
    }

    impl std::str::FromStr for Direction {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            match s {
                "U" | "3" => Ok(Self::Up),
                "R" | "0" => Ok(Self::Right),
                "D" | "1" => Ok(Self::Down),
                "L" | "2" => Ok(Self::Left),
                _ => Err(anyhow!("Invalid direction: {}", s)),
            }
        }
    }

    struct Instruction<'a> {
        direction: Direction,
        size: u64,
        colour: &'a str,
    }

    impl<'a> TryFrom<&'a str> for Instruction<'a> {
        type Error = anyhow::Error;

        fn try_from(value: &'a str) -> std::result::Result<Self, Self::Error> {
            let Some((direction_size, colour)) =
                value.strip_suffix(')').and_then(|s| s.split_once(" ("))
            else {
                bail!(
                    "Cannot split input into direction and size, and colour: {}",
                    value
                );
            };

            let Some((direction, size)) = direction_size.split_once(' ') else {
                bail!(
                    "Cannot split input into direction and size: {}",
                    direction_size
                );
            };

            let direction = direction.parse()?;

            let size = size.parse()?;

            Ok(Self {
                direction,
                size,
                colour,
            })
        }
    }

    impl Instruction<'_> {
        fn apply(&self, pos: Pos) -> Pos {
            match self.direction {
                Direction::Up => (pos.0, pos.1 - self.size as i64),
                Direction::Right => (pos.0 + self.size as i64, pos.1),
                Direction::Down => (pos.0, pos.1 + self.size as i64),
                Direction::Left => (pos.0 - self.size as i64, pos.1),
            }
        }

        fn try_convert_from_colour(self) -> Result<Self> {
            if !self.colour.is_ascii() {
                bail!("Colour is not ASCII");
            }
            if self.colour.len() != 7 || !self.colour.starts_with('#') {
                bail!("Invalid colour: {}", self.colour);
            }

            let direction = self.colour[6..].parse()?;

            let size = u64::from_str_radix(&self.colour[1..6], 16)?;

            Ok(Self {
                direction,
                size,
                colour: self.colour,
            })
        }
    }

    fn abs_distance(pos: Pos, other: Pos) -> u64 {
        pos.0.abs_diff(other.0) + pos.1.abs_diff(other.1)
    }

    fn lagoon_size(instructions: &[Instruction]) -> u64 {
        let positions = std::iter::once((0, 0))
            .chain(instructions.iter().scan((0, 0), |state, instruction| {
                *state = instruction.apply(*state);

                Some(*state)
            }))
            .collect::<Vec<_>>();

        let interior_area = positions
            .array_windows()
            .map(|[pos, other]| pos.0 * other.1 - other.0 * pos.1)
            .sum::<i64>()
            .unsigned_abs()
            / 2;

        let exterior_area = positions
            .array_windows()
            .map(|[pos, other]| abs_distance(*pos, *other))
            .sum::<u64>()
            / 2
            + 1;

        interior_area + exterior_area
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "R 6 (#70c710)
D 5 (#0dc571)
L 2 (#5713f0)
D 2 (#d2c081)
R 2 (#59c680)
D 2 (#411b91)
L 5 (#8ceee2)
U 2 (#caa173)
L 1 (#1b58a2)
U 2 (#caa171)
R 2 (#7807d2)
U 3 (#a77fa3)
L 2 (#015232)
U 2 (#7a21e3)";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 62);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 952408144115);
        }
    }
}
