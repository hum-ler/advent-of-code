use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{
        cmp::min,
        collections::{HashMap, HashSet},
        str::FromStr,
    };

    use anyhow::{Context, Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let wires = input
            .lines()
            .map(str::parse::<Wire>)
            .collect::<Result<Vec<_>>>()?;
        if wires.len() != 2 {
            bail!("Invalid input (not 2 wires): {}", input);
        }

        let wire_0_trace = wires[0].iter().collect::<HashSet<_>>();

        wires[1]
            .iter()
            .fold(None, |acc, pos| {
                if wire_0_trace.contains(&pos) {
                    let distance = manhattan_distance_from_origin(&pos);

                    acc.map_or_else(
                        || Some(distance),
                        |prev_distance| Some(min(prev_distance, distance)),
                    )
                } else {
                    acc
                }
            })
            .ok_or(anyhow!("Cannot find intersection"))
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let wires = input
            .lines()
            .map(str::parse::<Wire>)
            .collect::<Result<Vec<_>>>()?;
        if wires.len() != 2 {
            bail!("Invalid input (not 2 wires): {}", input);
        }

        // (pos => min_steps)
        let mut wire_0_trace = HashMap::new();
        wires[0].iter().enumerate().for_each(|(steps, pos)| {
            wire_0_trace.entry(pos).or_insert(steps + 1);
        });

        wires[1]
            .iter()
            .enumerate()
            .fold(None, |acc, (steps, pos)| {
                if wire_0_trace.contains_key(&pos) {
                    let combined_steps = steps + 1 + wire_0_trace[&pos];

                    acc.map_or_else(
                        || Some(combined_steps),
                        |prev_combined_steps| Some(min(prev_combined_steps, combined_steps)),
                    )
                } else {
                    acc
                }
            })
            .context("Cannot find intersection")
    }

    /// (row, col)
    type Pos = (i32, i32);

    #[derive(Clone, Copy)]
    enum Direction {
        Up(u32),
        Right(u32),
        Down(u32),
        Left(u32),
    }

    impl FromStr for Direction {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((direction, distance)) = s.split_at_checked(1) else {
                bail!("Cannot split input into direction and distance: {}", s);
            };

            let distance = distance.parse()?;

            match direction {
                "U" => Ok(Self::Up(distance)),
                "R" => Ok(Self::Right(distance)),
                "D" => Ok(Self::Down(distance)),
                "L" => Ok(Self::Left(distance)),
                _ => Err(anyhow!("Invalid direction: {}", direction)),
            }
        }
    }

    struct Wire {
        directions: Vec<Direction>,
    }

    impl FromStr for Wire {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let directions = s
                .split_terminator(',')
                .map(str::parse)
                .collect::<Result<Vec<_>>>()?;

            Ok(Self { directions })
        }
    }

    impl Wire {
        fn iter(&self) -> impl Iterator<Item = Pos> {
            WireIterator::from(self)
        }
    }

    struct WireIterator {
        /// The directions as cloned from the original [Wire], in reverse order for popping.
        remaining_directions: Vec<Direction>,

        /// The remaining iterations for curr_direction. When this counts down to 0, we should pop
        /// from remaining_directions to replace curr_direction.
        remaining_distance: u32,

        /// The curr direction to move curr_pos.
        curr_direction: Direction,

        /// The curr pos of the [Wire].
        curr_pos: Pos,
    }

    impl From<&Wire> for WireIterator {
        fn from(value: &Wire) -> Self {
            let mut remaining_directions = value.directions.clone();
            remaining_directions.reverse();

            Self {
                remaining_directions,
                remaining_distance: 0,
                curr_direction: Direction::Up(1),
                curr_pos: (0, 0),
            }
        }
    }

    impl Iterator for WireIterator {
        type Item = Pos;

        fn next(&mut self) -> Option<Self::Item> {
            if self.remaining_distance == 0 {
                self.curr_direction = self.remaining_directions.pop()?;

                match self.curr_direction {
                    Direction::Up(distance)
                    | Direction::Right(distance)
                    | Direction::Down(distance)
                    | Direction::Left(distance) => {
                        self.remaining_distance = distance;
                    }
                }
            }

            self.remaining_distance -= 1;
            match self.curr_direction {
                Direction::Up(_) => self.curr_pos = (self.curr_pos.0 - 1, self.curr_pos.1),
                Direction::Right(_) => self.curr_pos = (self.curr_pos.0, self.curr_pos.1 + 1),
                Direction::Down(_) => self.curr_pos = (self.curr_pos.0 + 1, self.curr_pos.1),
                Direction::Left(_) => self.curr_pos = (self.curr_pos.0, self.curr_pos.1 - 1),
            }

            Some(self.curr_pos)
        }
    }

    fn manhattan_distance_from_origin(pos: &Pos) -> u32 {
        pos.0.unsigned_abs() + pos.1.unsigned_abs()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1_a() {
            let input = r"R8,U5,L5,D3
U7,R6,D4,L4";

            assert_eq!(part_1(input).unwrap(), 6);
        }

        #[test]
        fn example_1_b() {
            let input = r"R75,D30,R83,U83,L12,D49,R71,U7,L72
U62,R66,U55,R34,D71,R55,D58,R83";

            assert_eq!(part_1(input).unwrap(), 159);
        }

        #[test]
        fn example_1_c() {
            let input = r"R98,U47,R26,D63,R33,U87,L62,D20,R33,U53,R51
U98,R91,D20,R16,D67,R40,U7,R15,U6,R7";

            assert_eq!(part_1(input).unwrap(), 135);
        }

        #[test]
        fn example_2_a() {
            let input = r"R8,U5,L5,D3
U7,R6,D4,L4";

            assert_eq!(part_2(input).unwrap(), 30)
        }

        #[test]
        fn example_2_b() {
            let input = r"R75,D30,R83,U83,L12,D49,R71,U7,L72
U62,R66,U55,R34,D71,R55,D58,R83";

            assert_eq!(part_2(input).unwrap(), 610);
        }

        #[test]
        fn example_2_c() {
            let input = r"R98,U47,R26,D63,R33,U87,L62,D20,R33,U53,R51
U98,R91,D20,R16,D67,R40,U7,R15,U6,R7";

            assert_eq!(part_2(input).unwrap(), 410);
        }
    }
}
