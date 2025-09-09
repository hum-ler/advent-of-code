use std::str::FromStr;

use anyhow::{Result, anyhow};

/// Index of register a into [Computer::registers].
pub const REGISTER_A: usize = 0;

/// Index of register b into [Computer::registers].
pub const REGISTER_B: usize = 1;

/// Index of register c into [Computer::registers].
pub const REGISTER_C: usize = 2;

/// Index of register d into [Computer::registers].
pub const REGISTER_D: usize = 3;

type Registers = [i32; 4];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Argument {
    Register(usize),
    Value(i32),
}

impl FromStr for Argument {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "a" => Ok(Self::Register(REGISTER_A)),
            "b" => Ok(Self::Register(REGISTER_B)),
            "c" => Ok(Self::Register(REGISTER_C)),
            "d" => Ok(Self::Register(REGISTER_D)),
            value => Ok(Self::Value(value.parse()?)),
        }
    }
}

impl Argument {
    /// Resolves an [Argument] to the actual integer value.
    fn resolve(&self, registers: &Registers) -> i32 {
        match self {
            Argument::Register(register) => registers[*register],
            Argument::Value(value) => *value,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Instruction {
    Cpy(Argument, Argument),
    Inc(Argument),
    Dec(Argument),
    Jnz(Argument, Argument),
    Tgl(Argument),
    Mul(Argument, Argument, Argument),
    Out(Argument),
}

impl FromStr for Instruction {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let tokens = s.split_whitespace().collect::<Vec<_>>();

        match (tokens.first(), tokens.len()) {
            (Some(&"cpy"), 3) => Ok(Self::Cpy(
                Argument::from_str(tokens[1])?,
                Argument::from_str(tokens[2])?,
            )),
            (Some(&"inc"), 2) => Ok(Self::Inc(Argument::from_str(tokens[1])?)),
            (Some(&"dec"), 2) => Ok(Self::Dec(Argument::from_str(tokens[1])?)),
            (Some(&"jnz"), 3) => Ok(Self::Jnz(
                Argument::from_str(tokens[1])?,
                Argument::from_str(tokens[2])?,
            )),
            (Some(&"tgl"), 2) => Ok(Self::Tgl(Argument::from_str(tokens[1])?)),
            (Some(&"mul"), 4) => Ok(Self::Mul(
                Argument::from_str(tokens[1])?,
                Argument::from_str(tokens[2])?,
                Argument::from_str(tokens[3])?,
            )),
            (Some(&"out"), 2) => Ok(Self::Out(Argument::from_str(tokens[1])?)),
            _ => Err(anyhow!("Invalid instruction: {}", s)),
        }
    }
}

impl Instruction {
    fn exec(&self, computer: &mut Computer) {
        match self {
            Self::Cpy(argument, Argument::Register(register)) => {
                computer.registers[*register] = argument.resolve(&computer.registers);
                computer.ip += 1;
            }
            Self::Inc(Argument::Register(register)) => {
                computer.registers[*register] += 1;
                computer.ip += 1;
            }
            Self::Dec(Argument::Register(register)) => {
                computer.registers[*register] -= 1;
                computer.ip += 1;
            }
            Self::Jnz(argument, steps) => {
                if argument.resolve(&computer.registers) != 0 {
                    computer.ip += steps.resolve(&computer.registers) as isize;
                } else {
                    computer.ip += 1;
                }
            }
            Self::Tgl(steps) => {
                let index = computer.ip + steps.resolve(&computer.registers) as isize;
                if index >= 0 && index < computer.program.len() as isize {
                    computer.program[index as usize] = match computer.program[index as usize] {
                        Self::Cpy(argument_1, argument_2) => Self::Jnz(argument_1, argument_2),
                        Self::Inc(argument) => Self::Dec(argument),
                        Self::Dec(argument) => Self::Inc(argument),
                        Self::Jnz(argument_1, argument_2) => Self::Cpy(argument_1, argument_2),
                        Self::Tgl(argument) => Self::Inc(argument),
                        Self::Mul(argument_1, argument_2, argument_3) => {
                            Self::Mul(argument_1, argument_2, argument_3)
                        }
                        Self::Out(argument) => Self::Inc(argument),
                    }
                }

                computer.ip += 1;
            }
            Self::Mul(operand_1, operand_2, Argument::Register(register)) => {
                computer.registers[*register] =
                    operand_1.resolve(&computer.registers) * operand_2.resolve(&computer.registers);
                computer.ip += 1;
            }
            Self::Out(argument) => {
                computer.output.push(argument.resolve(&computer.registers));
                computer.ip += 1;
            }
            _ => {}
        }
    }
}

/// A assembunny computer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Computer {
    /// Array of the 4 registers.
    pub registers: Registers,

    /// The list of all instructions in the program.
    program: Vec<Instruction>,

    /// The instruction pointer.
    ip: isize,

    /// Buffer for program output.
    output: Vec<i32>,
}

impl FromStr for Computer {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let program = s.lines().map(str::parse).collect::<Result<Vec<_>>>()?;

        Ok(Self {
            program,
            ..Default::default()
        })
    }
}

impl Computer {
    /// Executes the program to completion.
    pub fn run(&mut self) {
        while self.ip >= 0 && self.ip < self.program.len() as isize {
            let instruction = self.program[self.ip as usize];
            instruction.exec(self);
        }
    }

    /// Executes the program to completion, or until output reaches the given size.
    pub fn run_with_output(&mut self, max_output_len: usize) -> ProgramOutput {
        while self.ip >= 0 && self.ip < self.program.len() as isize {
            let instruction = self.program[self.ip as usize];
            instruction.exec(self);

            if self.output.len() >= max_output_len {
                return ProgramOutput::MaxOutputLenReached(self.output.clone());
            }
        }

        ProgramOutput::ProgramTerminated(self.output.clone())
    }
}

/// Output for [Computer::run_with_output].
pub enum ProgramOutput {
    /// Program terminated normally.
    ProgramTerminated(Vec<i32>),

    /// Output reached max buffer size.
    MaxOutputLenReached(Vec<i32>),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tgl() {
        let mut computer = Computer {
            program: vec![
                Instruction::Tgl(Argument::Value(2)),
                Instruction::Cpy(Argument::Value(10), Argument::Register(REGISTER_A)),
                Instruction::Cpy(Argument::Value(1), Argument::Register(REGISTER_A)),
            ],
            ..Default::default()
        };
        computer.run();
        assert_eq!(
            computer,
            Computer {
                registers: [10, 0, 0, 0],
                program: vec![
                    Instruction::Tgl(Argument::Value(2)),
                    Instruction::Cpy(Argument::Value(10), Argument::Register(REGISTER_A)),
                    Instruction::Jnz(Argument::Value(1), Argument::Register(REGISTER_A)),
                ],
                ip: 12,
                ..Default::default()
            }
        );

        let mut computer = Computer {
            program: vec![
                Instruction::Tgl(Argument::Value(2)),
                Instruction::Cpy(Argument::Value(10), Argument::Register(REGISTER_A)),
                Instruction::Jnz(Argument::Value(1), Argument::Register(REGISTER_A)),
            ],
            ..Default::default()
        };
        computer.run();
        assert_eq!(
            computer,
            Computer {
                registers: [1, 0, 0, 0],
                program: vec![
                    Instruction::Tgl(Argument::Value(2)),
                    Instruction::Cpy(Argument::Value(10), Argument::Register(REGISTER_A)),
                    Instruction::Cpy(Argument::Value(1), Argument::Register(REGISTER_A)),
                ],
                ip: 3,
                ..Default::default()
            }
        );

        let mut computer = Computer {
            program: vec![
                Instruction::Tgl(Argument::Value(2)),
                Instruction::Cpy(Argument::Value(10), Argument::Register(REGISTER_A)),
                Instruction::Inc(Argument::Register(REGISTER_A)),
            ],
            ..Default::default()
        };
        computer.run();
        assert_eq!(
            computer,
            Computer {
                registers: [9, 0, 0, 0],
                program: vec![
                    Instruction::Tgl(Argument::Value(2)),
                    Instruction::Cpy(Argument::Value(10), Argument::Register(REGISTER_A)),
                    Instruction::Dec(Argument::Register(REGISTER_A)),
                ],
                ip: 3,
                ..Default::default()
            }
        );

        let mut computer = Computer {
            program: vec![
                Instruction::Tgl(Argument::Value(2)),
                Instruction::Cpy(Argument::Value(10), Argument::Register(REGISTER_A)),
                Instruction::Dec(Argument::Register(REGISTER_A)),
            ],
            ..Default::default()
        };
        computer.run();
        assert_eq!(
            computer,
            Computer {
                registers: [11, 0, 0, 0],
                program: vec![
                    Instruction::Tgl(Argument::Value(2)),
                    Instruction::Cpy(Argument::Value(10), Argument::Register(REGISTER_A)),
                    Instruction::Inc(Argument::Register(REGISTER_A)),
                ],
                ip: 3,
                ..Default::default()
            }
        );

        let mut computer = Computer {
            program: vec![
                Instruction::Tgl(Argument::Register(REGISTER_A)),
                Instruction::Inc(Argument::Register(REGISTER_A)),
            ],
            ..Default::default()
        };
        computer.run();
        assert_eq!(
            computer,
            Computer {
                registers: [1, 0, 0, 0],
                program: vec![
                    Instruction::Inc(Argument::Register(REGISTER_A)),
                    Instruction::Inc(Argument::Register(REGISTER_A)),
                ],
                ip: 2,
                ..Default::default()
            }
        );
    }

    #[test]
    fn test_mul() {
        let mut loop_adder = Computer {
            program: vec![
                Instruction::Cpy(Argument::Value(3), Argument::Register(REGISTER_A)),
                Instruction::Cpy(Argument::Value(4), Argument::Register(REGISTER_B)),
                Instruction::Inc(Argument::Register(REGISTER_C)),
                Instruction::Dec(Argument::Register(REGISTER_B)),
                Instruction::Jnz(Argument::Register(REGISTER_B), Argument::Value(-2)),
                Instruction::Dec(Argument::Register(REGISTER_A)),
                Instruction::Jnz(Argument::Register(REGISTER_A), Argument::Value(-5)),
            ],
            ..Default::default()
        };
        loop_adder.run();

        let mut multiplier = Computer {
            program: vec![
                Instruction::Cpy(Argument::Value(3), Argument::Register(REGISTER_A)),
                Instruction::Cpy(Argument::Value(4), Argument::Register(REGISTER_B)),
                Instruction::Mul(
                    Argument::Register(REGISTER_A),
                    Argument::Register(REGISTER_B),
                    Argument::Register(REGISTER_C),
                ),
                Instruction::Cpy(Argument::Value(0), Argument::Register(REGISTER_A)),
                Instruction::Cpy(Argument::Value(0), Argument::Register(REGISTER_B)),
            ],
            ..Default::default()
        };
        multiplier.run();

        assert_eq!(loop_adder.registers, multiplier.registers);
    }
}
