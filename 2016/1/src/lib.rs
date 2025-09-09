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

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let mut movement = Movement::from_str(input)?;

        movement.run();

        Ok(movement.manhanttan_distance())
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let mut movement = Movement::from_str(input)?;

        movement.run_and_stop_at_double_visit();

        Ok(movement.manhanttan_distance())
    }

    /// (row, col)
    type Pos = (i32, i32);

    #[derive(Clone, Copy)]
    enum Facing {
        North,
        East,
        South,
        West,
    }

    struct Movement {
        pos: Pos,
        facing: Facing,
        instructions: Vec<Instruction>,
    }

    impl FromStr for Movement {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let instructions = s
                .split_terminator(", ")
                .map(Instruction::from_str)
                .collect::<Result<Vec<_>>>()?;

            Ok(Self {
                pos: (0, 0),
                facing: Facing::North,
                instructions,
            })
        }
    }

    impl Movement {
        fn run(&mut self) {
            self.instructions.iter().for_each(|instruction| {
                (self.pos, self.facing) = instruction.exec(self.pos, self.facing)
            });
        }

        fn run_and_stop_at_double_visit(&mut self) {
            let mut visited = HashSet::new();
            visited.insert(self.pos);

            for instruction in &self.instructions {
                let (pos, facing) = instruction.exec(self.pos, self.facing);

                self.facing = facing;

                // Generate the steps.
                //
                // Need to collect because otherwise, the signatures of the arms are different.
                let steps: Vec<Pos> = match facing {
                    Facing::North => (pos.0..self.pos.0).rev().map(|row| (row, pos.1)).collect(),
                    Facing::East => (self.pos.1 + 1..=pos.1).map(|col| (pos.0, col)).collect(),
                    Facing::South => (self.pos.0 + 1..=pos.0).map(|row| (row, pos.1)).collect(),
                    Facing::West => (pos.1..self.pos.1).rev().map(|col| (pos.0, col)).collect(),
                };

                for pos in steps {
                    self.pos = pos;
                    if !visited.insert(self.pos) {
                        return;
                    }
                }
            }
        }

        fn manhanttan_distance(&self) -> u32 {
            self.pos.0.unsigned_abs() + self.pos.1.unsigned_abs()
        }
    }

    enum Instruction {
        Left(u8),
        Right(u8),
    }

    impl FromStr for Instruction {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((turn, distance)) = s.split_at_checked(1) else {
                return Err(anyhow!("Cannot split input into turn and distance: {}", s));
            };

            let distance = distance.parse()?;

            match turn {
                "L" => Ok(Self::Left(distance)),
                "R" => Ok(Self::Right(distance)),
                _ => Err(anyhow!("Invalid turn: {}", turn)),
            }
        }
    }

    impl Instruction {
        fn exec(&self, mut pos: Pos, mut facing: Facing) -> (Pos, Facing) {
            match self {
                Self::Left(distance) => match facing {
                    Facing::North => {
                        facing = Facing::West;
                        pos.1 -= *distance as i32;
                    }
                    Facing::East => {
                        facing = Facing::North;
                        pos.0 -= *distance as i32;
                    }
                    Facing::South => {
                        facing = Facing::East;
                        pos.1 += *distance as i32;
                    }
                    Facing::West => {
                        facing = Facing::South;
                        pos.0 += *distance as i32;
                    }
                },
                Instruction::Right(distance) => match facing {
                    Facing::North => {
                        facing = Facing::East;
                        pos.1 += *distance as i32;
                    }
                    Facing::East => {
                        facing = Facing::South;
                        pos.0 += *distance as i32;
                    }
                    Facing::South => {
                        facing = Facing::West;
                        pos.1 -= *distance as i32;
                    }
                    Facing::West => {
                        facing = Facing::North;
                        pos.0 -= *distance as i32;
                    }
                },
            }

            (pos, facing)
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("R2, L3").unwrap(), 5);
            assert_eq!(part_1("R2, R2, R2").unwrap(), 2);
            assert_eq!(part_1("R5, L5, R5, R3").unwrap(), 12);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2("R8, R4, R4, R8").unwrap(), 4);
        }
    }
}
