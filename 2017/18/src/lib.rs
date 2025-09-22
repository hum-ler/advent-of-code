use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::{HashMap, VecDeque};

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<i64> {
        let mut program = SoundProgram::try_from(input)?;

        program.run()?.ok_or(anyhow!("Cannot get rcv value"))
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let instructions = input
            .lines()
            .map(Instruction::try_from)
            .collect::<Result<Vec<_>>>()?;

        let mut program_0 = SyncProgram::new(0, instructions.clone())?;
        let mut program_1 = SyncProgram::new(1, instructions)?;

        let mut queue_0 = VecDeque::new(); // input for program_0, output for program_1
        let mut queue_1 = VecDeque::new(); // input for program_1, output for program_0

        loop {
            program_0.run_until_blocked(&mut queue_0, &mut queue_1)?;
            program_1.run_until_blocked(&mut queue_1, &mut queue_0)?;

            // Check for deadlock.
            if queue_0.is_empty() && queue_1.is_empty() {
                break;
            }
        }

        Ok(program_1.values_sent)
    }

    #[derive(Clone, Copy, Debug)]
    enum Argument<'a> {
        Register(&'a str),
        Value(i64),
    }

    impl<'a> From<&'a str> for Argument<'a> {
        fn from(value: &'a str) -> Self {
            match value.parse() {
                Ok(value) => Self::Value(value),
                Err(_) => Self::Register(value),
            }
        }
    }

    impl<'a> Argument<'a> {
        fn resolve(&self, registers: &mut Registers<'a>) -> i64 {
            match self {
                Argument::Register(register) => *registers.entry(*register).or_default(),
                Argument::Value(value) => *value,
            }
        }
    }

    #[derive(Clone, Copy, Debug)]
    enum Instruction<'a> {
        Snd(Argument<'a>),
        Set(Argument<'a>, Argument<'a>),
        Add(Argument<'a>, Argument<'a>),
        Mul(Argument<'a>, Argument<'a>),
        Mod(Argument<'a>, Argument<'a>),
        Rcv(Argument<'a>),
        Jgz(Argument<'a>, Argument<'a>),
    }

    impl<'a> TryFrom<&'a str> for Instruction<'a> {
        type Error = anyhow::Error;

        fn try_from(value: &'a str) -> std::result::Result<Self, Self::Error> {
            if value.starts_with("snd ") {
                let Some(argument) = value.strip_prefix("snd ") else {
                    return Err(anyhow!("Cannot extract argument from input: {}", value));
                };

                let argument = argument.into();

                Ok(Self::Snd(argument))
            } else if value.starts_with("set ") {
                let Some((argument_1, argument_2)) =
                    value.strip_prefix("set ").and_then(|s| s.split_once(' '))
                else {
                    return Err(anyhow!("Cannot split input into arguments: {}", value));
                };

                let argument_1 = argument_1.into();
                let argument_2 = argument_2.into();

                Ok(Self::Set(argument_1, argument_2))
            } else if value.starts_with("add ") {
                let Some((argument_1, argument_2)) =
                    value.strip_prefix("add ").and_then(|s| s.split_once(' '))
                else {
                    return Err(anyhow!("Cannot split input into arguments: {}", value));
                };

                let argument_1 = argument_1.into();
                let argument_2 = argument_2.into();

                Ok(Self::Add(argument_1, argument_2))
            } else if value.starts_with("mul ") {
                let Some((argument_1, argument_2)) =
                    value.strip_prefix("mul ").and_then(|s| s.split_once(' '))
                else {
                    return Err(anyhow!("Cannot split input into arguments: {}", value));
                };

                let argument_1 = argument_1.into();
                let argument_2 = argument_2.into();

                Ok(Self::Mul(argument_1, argument_2))
            } else if value.starts_with("mod ") {
                let Some((argument_1, argument_2)) =
                    value.strip_prefix("mod ").and_then(|s| s.split_once(' '))
                else {
                    return Err(anyhow!("Cannot split input into arguments: {}", value));
                };

                let argument_1 = argument_1.into();
                let argument_2 = argument_2.into();

                Ok(Self::Mod(argument_1, argument_2))
            } else if value.starts_with("rcv ") {
                let Some(argument) = value.strip_prefix("rcv ") else {
                    return Err(anyhow!("Cannot extract argument from input: {}", value));
                };

                let argument = argument.into();

                Ok(Self::Rcv(argument))
            } else if value.starts_with("jgz ") {
                let Some((argument_1, argument_2)) =
                    value.strip_prefix("jgz ").and_then(|s| s.split_once(' '))
                else {
                    return Err(anyhow!("Cannot split input into arguments: {}", value));
                };

                let argument_1 = argument_1.into();
                let argument_2 = argument_2.into();

                Ok(Self::Jgz(argument_1, argument_2))
            } else {
                Err(anyhow!("Invalid instruction: {}", value))
            }
        }
    }

    impl<'a> Instruction<'a> {
        fn exec(&self, registers: &mut Registers<'a>, ip: &mut isize) -> Result<Option<i64>> {
            match self {
                Self::Snd(argument) => {
                    *registers.entry(SND_REGISTER).or_default() = argument.resolve(registers);
                    *ip += 1;
                }
                Self::Set(Argument::Register(register), argument) => {
                    *registers.entry(*register).or_default() = argument.resolve(registers);
                    *ip += 1;
                }
                Self::Add(Argument::Register(register), argument) => {
                    *registers.entry(*register).or_default() += argument.resolve(registers);
                    *ip += 1;
                }
                Self::Mul(Argument::Register(register), argument) => {
                    *registers.entry(*register).or_default() *= argument.resolve(registers);
                    *ip += 1;
                }
                Self::Mod(Argument::Register(register), argument) => {
                    *registers.entry(*register).or_default() %= argument.resolve(registers);
                    *ip += 1;
                }
                Self::Rcv(argument) => {
                    *ip += 1;

                    if argument.resolve(registers) != 0 {
                        return Ok(Some(*registers.entry(SND_REGISTER).or_default()));
                    }
                }
                Self::Jgz(argument_1, argument_2) => {
                    if argument_1.resolve(registers) > 0 {
                        *ip += argument_2.resolve(registers) as isize;
                    } else {
                        *ip += 1;
                    }
                }
                Self::Set(..) | Self::Add(..) | Self::Mul(..) | Self::Mod(..) => {
                    return Err(anyhow!("Invalid instruction: {:?}", self));
                }
            }

            Ok(None)
        }
    }

    const SND_REGISTER: &str = "snd";

    type Registers<'a> = HashMap<&'a str, i64>;

    #[derive(Default)]
    struct SoundProgram<'a> {
        registers: Registers<'a>,
        instructions: Vec<Instruction<'a>>,
        ip: isize,
    }

    impl<'a> TryFrom<&'a str> for SoundProgram<'a> {
        type Error = anyhow::Error;

        fn try_from(value: &'a str) -> std::result::Result<Self, Self::Error> {
            let instructions = value
                .lines()
                .map(Instruction::try_from)
                .collect::<Result<Vec<_>>>()?;

            Ok(Self {
                instructions,
                ..Default::default()
            })
        }
    }

    impl SoundProgram<'_> {
        fn run(&mut self) -> Result<Option<i64>> {
            while self.ip >= 0 && self.ip < self.instructions.len() as isize {
                if let Some(rcv) =
                    self.instructions[self.ip as usize].exec(&mut self.registers, &mut self.ip)?
                {
                    return Ok(Some(rcv));
                }
            }

            Ok(None)
        }
    }

    #[derive(Default)]
    struct SyncProgram<'a> {
        registers: Registers<'a>,
        instructions: Vec<Instruction<'a>>,
        ip: isize,
        values_sent: usize,
    }

    impl<'a> SyncProgram<'a> {
        fn new(id: i64, instructions: Vec<Instruction<'a>>) -> Result<Self> {
            let mut registers = Registers::default();
            registers.entry("p").or_insert(id);

            Ok(Self {
                registers,
                instructions,
                ..Default::default()
            })
        }

        /// Runs this [SyncProgram] until it is blocked by a [Instruction::Rcv] and an empty input
        /// queue.
        ///
        /// It is expected that the program will eventually reach a deadlock with the other program.
        /// Returns an Err if the program terminates normally instead.
        fn run_until_blocked(
            &mut self,
            input: &mut VecDeque<i64>,
            output: &mut VecDeque<i64>,
        ) -> Result<()> {
            while self.ip >= 0 && self.ip < self.instructions.len() as isize {
                // Handle "snd" and "rcv" out of band.
                match self.instructions[self.ip as usize] {
                    Instruction::Snd(argument) => {
                        output.push_back(argument.resolve(&mut self.registers));
                        self.ip += 1;
                        self.values_sent += 1;
                    }
                    Instruction::Rcv(Argument::Register(register)) => {
                        if let Some(value) = input.pop_front() {
                            *self.registers.entry(register).or_default() = value;
                            self.ip += 1;
                        } else {
                            // Blocked, so yield. Note that we are not updating ip, so that we will
                            // return to this "rcv" when we continue this program later.
                            return Ok(());
                        }
                    }
                    Instruction::Rcv(..) => {
                        return Err(anyhow!("Attempt to rcv to value argument"));
                    }
                    instruction => {
                        instruction.exec(&mut self.registers, &mut self.ip)?;
                    }
                }
            }

            Err(anyhow!("Program terminated normally"))
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"set a 1
add a 2
mul a a
mod a 5
snd a
set a 0
rcv a
jgz a -1
set a 1
jgz a -2";

            assert_eq!(part_1(input).unwrap(), 4);
        }

        #[test]
        fn example_2() {
            let input = r"snd 1
snd 2
snd p
rcv a
rcv b
rcv c
rcv d";

            assert_eq!(part_2(input).unwrap(), 3);
        }
    }
}
