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

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let instructions = input
            .lines()
            .map(str::parse::<Instruction>)
            .collect::<Result<Vec<_>>>()?;

        let mut ship = Ship::default();

        instructions
            .iter()
            .for_each(|instruction| ship.navigate_ship(instruction));

        Ok(manhattan_distance(&(0, 0), &ship.pos))
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let instructions = input
            .lines()
            .map(str::parse::<Instruction>)
            .collect::<Result<Vec<_>>>()?;

        let mut ship = Ship::default();

        instructions
            .iter()
            .for_each(|instruction| ship.navigate_by_waypoint(instruction));

        Ok(manhattan_distance(&(0, 0), &ship.pos))
    }

    /// (x, y)
    type Pos = (i32, i32);

    enum Angle {
        Deg90,
        Deg180,
        Deg270,
    }

    impl FromStr for Angle {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            match s {
                "90" => Ok(Self::Deg90),
                "180" => Ok(Self::Deg180),
                "270" => Ok(Self::Deg270),
                _ => Err(anyhow!("Invalid angle: {}", s)),
            }
        }
    }

    #[derive(Clone, Copy)]
    enum Facing {
        North,
        East,
        South,
        West,
    }

    impl Facing {
        fn turn_left(self, angle: &Angle) -> Self {
            match (self, angle) {
                (Self::North, Angle::Deg90) => Self::West,
                (Self::North, Angle::Deg180) => Self::South,
                (Self::North, Angle::Deg270) => Self::East,
                (Self::East, Angle::Deg90) => Self::North,
                (Self::East, Angle::Deg180) => Self::West,
                (Self::East, Angle::Deg270) => Self::South,
                (Self::South, Angle::Deg90) => Self::East,
                (Self::South, Angle::Deg180) => Self::North,
                (Self::South, Angle::Deg270) => Self::West,
                (Self::West, Angle::Deg90) => Self::South,
                (Self::West, Angle::Deg180) => Self::East,
                (Self::West, Angle::Deg270) => Self::North,
            }
        }

        fn turn_right(self, angle: &Angle) -> Self {
            match (self, angle) {
                (Self::North, Angle::Deg90) => Self::East,
                (Self::North, Angle::Deg180) => Self::South,
                (Self::North, Angle::Deg270) => Self::West,
                (Self::East, Angle::Deg90) => Self::South,
                (Self::East, Angle::Deg180) => Self::West,
                (Self::East, Angle::Deg270) => Self::North,
                (Self::South, Angle::Deg90) => Self::West,
                (Self::South, Angle::Deg180) => Self::North,
                (Self::South, Angle::Deg270) => Self::East,
                (Self::West, Angle::Deg90) => Self::North,
                (Self::West, Angle::Deg180) => Self::East,
                (Self::West, Angle::Deg270) => Self::South,
            }
        }
    }

    enum Instruction {
        North(i32),
        South(i32),
        East(i32),
        West(i32),
        Left(Angle),
        Right(Angle),
        Forward(i32),
    }

    impl FromStr for Instruction {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let (instruction, units) = s.split_at(1);

            match instruction {
                "N" => {
                    let units = units.parse()?;

                    Ok(Self::North(units))
                }
                "S" => {
                    let units = units.parse()?;

                    Ok(Self::South(units))
                }
                "E" => {
                    let units = units.parse()?;

                    Ok(Self::East(units))
                }
                "W" => {
                    let units = units.parse()?;

                    Ok(Self::West(units))
                }
                "L" => {
                    let angle = units.parse()?;

                    Ok(Self::Left(angle))
                }
                "R" => {
                    let angle = units.parse()?;

                    Ok(Self::Right(angle))
                }
                "F" => {
                    let units = units.parse()?;

                    Ok(Self::Forward(units))
                }
                _ => Err(anyhow!("Invalid instruction: {}", instruction)),
            }
        }
    }

    /// Represents the ship.
    struct Ship {
        /// The [Pos] of the [Ship].
        pos: Pos,

        /// The [Pos] of the waypoint.
        waypoint: Pos,

        /// The [Facing] of the [Ship].
        facing: Facing,
    }

    impl Default for Ship {
        fn default() -> Self {
            Self {
                pos: Default::default(),
                waypoint: (10, -1),
                facing: Facing::East,
            }
        }
    }

    impl Ship {
        fn navigate_ship(&mut self, instruction: &Instruction) {
            match instruction {
                Instruction::North(units) => {
                    self.pos = (self.pos.0, self.pos.1 - units);
                }
                Instruction::South(units) => {
                    self.pos = (self.pos.0, self.pos.1 + units);
                }
                Instruction::East(units) => {
                    self.pos = (self.pos.0 + units, self.pos.1);
                }
                Instruction::West(units) => {
                    self.pos = (self.pos.0 - units, self.pos.1);
                }
                Instruction::Left(angle) => {
                    self.facing = self.facing.turn_left(angle);
                }
                Instruction::Right(angle) => {
                    self.facing = self.facing.turn_right(angle);
                }
                Instruction::Forward(units) => match self.facing {
                    Facing::North => {
                        self.pos = (self.pos.0, self.pos.1 - units);
                    }
                    Facing::East => {
                        self.pos = (self.pos.0 + units, self.pos.1);
                    }
                    Facing::South => {
                        self.pos = (self.pos.0, self.pos.1 + units);
                    }
                    Facing::West => {
                        self.pos = (self.pos.0 - units, self.pos.1);
                    }
                },
            }
        }

        fn navigate_by_waypoint(&mut self, instruction: &Instruction) {
            match instruction {
                Instruction::North(units) => {
                    self.waypoint = (self.waypoint.0, self.waypoint.1 - units);
                }
                Instruction::South(units) => {
                    self.waypoint = (self.waypoint.0, self.waypoint.1 + units);
                }
                Instruction::East(units) => {
                    self.waypoint = (self.waypoint.0 + units, self.waypoint.1);
                }
                Instruction::West(units) => {
                    self.waypoint = (self.waypoint.0 - units, self.waypoint.1);
                }
                Instruction::Left(angle) => match angle {
                    Angle::Deg90 => {
                        self.waypoint = (self.waypoint.1, -self.waypoint.0);
                    }
                    Angle::Deg180 => {
                        self.waypoint = (-self.waypoint.0, -self.waypoint.1);
                    }
                    Angle::Deg270 => {
                        self.waypoint = (-self.waypoint.1, self.waypoint.0);
                    }
                },
                Instruction::Right(angle) => match angle {
                    Angle::Deg90 => {
                        self.waypoint = (-self.waypoint.1, self.waypoint.0);
                    }
                    Angle::Deg180 => {
                        self.waypoint = (-self.waypoint.0, -self.waypoint.1);
                    }
                    Angle::Deg270 => {
                        self.waypoint = (self.waypoint.1, -self.waypoint.0);
                    }
                },
                Instruction::Forward(iterations) => {
                    self.pos = (
                        self.pos.0 + iterations * self.waypoint.0,
                        self.pos.1 + iterations * self.waypoint.1,
                    );
                }
            }
        }
    }

    fn manhattan_distance(pos: &Pos, other: &Pos) -> u32 {
        pos.0.abs_diff(other.0) + pos.1.abs_diff(other.1)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"F10
N3
F7
R90
F11";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 25);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 286);
        }
    }
}
