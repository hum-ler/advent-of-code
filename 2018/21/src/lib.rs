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

    use anyhow::{Context, Result, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        // See https://www.reddit.com/r/adventofcode/comments/a86jgt/2018_day_21_solutions.
        //
        // Try to locate the operation that compares register 0 to another register.

        let (index, register_to_compare) = find_register_0_comparison(input)?;

        let mut device = Device::try_from(input)?;

        while device.registers[device.ip_register] != index {
            device.step()?;
        }

        Ok(device.registers[register_to_compare])
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let (index, register_to_compare) = find_register_0_comparison(input)?;

        let mut device = Device::try_from(input)?;

        let mut compared_values = HashSet::new();
        let mut last_compared_value = None;

        loop {
            device.step()?;

            if device.registers[device.ip_register] == index {
                if !compared_values.insert(device.registers[register_to_compare]) {
                    return last_compared_value.context("Cannot retrieve the last compared value");
                } else {
                    last_compared_value = Some(device.registers[register_to_compare]);
                }
            }
        }
    }

    struct Instruction<'a> {
        op: &'a str,
        arguments: [usize; 3],
    }

    impl<'a> TryFrom<&'a str> for Instruction<'a> {
        type Error = anyhow::Error;

        fn try_from(value: &'a str) -> std::result::Result<Self, Self::Error> {
            let tokens = value.split_whitespace().collect::<Vec<_>>();
            if tokens.len() != 4 {
                bail!("Invalid instruction: {}", value);
            }

            let arguments = tokens
                .iter()
                .skip(1)
                .map(|token| token.parse())
                .collect::<Result<Vec<_>, _>>()?;

            Ok(Self {
                op: tokens[0],
                arguments: [arguments[0], arguments[1], arguments[2]],
            })
        }
    }

    struct Device<'a> {
        registers: [usize; 6],
        ip: usize,
        ip_register: usize,
        program: Vec<Instruction<'a>>,
    }

    impl<'a> TryFrom<&'a str> for Device<'a> {
        type Error = anyhow::Error;

        fn try_from(value: &'a str) -> std::result::Result<Self, Self::Error> {
            let lines = value.lines().collect::<Vec<_>>();
            if lines.is_empty() {
                bail!("Invalid input (empty)");
            }

            let Some(ip_register) = lines[0].strip_prefix("#ip ") else {
                bail!("Cannot extract IP register from input: {}", lines[0]);
            };
            let ip_register = ip_register.parse()?;

            let program = lines
                .into_iter()
                .skip(1)
                .map(Instruction::try_from)
                .collect::<Result<Vec<_>>>()?;

            Ok(Self {
                registers: Default::default(),
                ip: Default::default(),
                ip_register,
                program,
            })
        }
    }

    impl Device<'_> {
        fn step(&mut self) -> Result<()> {
            self.registers[self.ip_register] = self.ip;

            Self::execute_op(&self.program[self.ip], &mut self.registers)?;

            self.ip = self.registers[self.ip_register] + 1;

            Ok(())
        }

        fn execute_op(instruction: &Instruction, registers: &mut [usize; 6]) -> Result<()> {
            match instruction.op {
                "addr" => {
                    registers[instruction.arguments[2]] =
                        registers[instruction.arguments[0]] + registers[instruction.arguments[1]];
                }
                "addi" => {
                    registers[instruction.arguments[2]] =
                        registers[instruction.arguments[0]] + instruction.arguments[1];
                }
                "mulr" => {
                    registers[instruction.arguments[2]] =
                        registers[instruction.arguments[0]] * registers[instruction.arguments[1]];
                }
                "muli" => {
                    registers[instruction.arguments[2]] =
                        registers[instruction.arguments[0]] * instruction.arguments[1];
                }
                "banr" => {
                    registers[instruction.arguments[2]] =
                        registers[instruction.arguments[0]] & registers[instruction.arguments[1]];
                }
                "bani" => {
                    registers[instruction.arguments[2]] =
                        registers[instruction.arguments[0]] & instruction.arguments[1];
                }
                "borr" => {
                    registers[instruction.arguments[2]] =
                        registers[instruction.arguments[0]] | registers[instruction.arguments[1]];
                }
                "bori" => {
                    registers[instruction.arguments[2]] =
                        registers[instruction.arguments[0]] | instruction.arguments[1];
                }
                "setr" => registers[instruction.arguments[2]] = registers[instruction.arguments[0]],
                "seti" => registers[instruction.arguments[2]] = instruction.arguments[0],
                "gtir" => {
                    registers[instruction.arguments[2]] =
                        (instruction.arguments[0] > registers[instruction.arguments[1]]) as usize;
                }
                "gtri" => {
                    registers[instruction.arguments[2]] =
                        (registers[instruction.arguments[0]] > instruction.arguments[1]) as usize;
                }
                "gtrr" => {
                    registers[instruction.arguments[2]] = (registers[instruction.arguments[0]]
                        > registers[instruction.arguments[1]])
                        as usize;
                }
                "eqir" => {
                    registers[instruction.arguments[2]] =
                        (instruction.arguments[0] == registers[instruction.arguments[1]]) as usize;
                }
                "eqri" => {
                    registers[instruction.arguments[2]] =
                        (registers[instruction.arguments[0]] == instruction.arguments[1]) as usize;
                }
                "eqrr" => {
                    registers[instruction.arguments[2]] = (registers[instruction.arguments[0]]
                        == registers[instruction.arguments[1]])
                        as usize;
                }
                _ => bail!("Invalid op: {}", instruction.op),
            }

            Ok(())
        }
    }

    /// Finds the operation that compares the value in register 0 with another register.
    ///
    /// Returns the index of the operation within the program (*not the line in the input!*), and
    /// the index of the register that register 0 is being compared to.
    fn find_register_0_comparison(input: &str) -> Result<(usize, usize)> {
        // The input in our case uses "eqrr" but it could also use either "eqri" or "eqir".
        let Some((index, register_0_comparison)) = input
            .lines()
            .enumerate()
            .find(|(_, s)| s.starts_with("eqrr") && s.contains('0') && !s.ends_with(" 0"))
        else {
            bail!("Cannot find op that compares to register 0");
        };

        let Some(arguments) = register_0_comparison
            .strip_prefix("eqrr ")
            .map(|s| s.split_terminator(' ').collect::<Vec<_>>())
        else {
            bail!(
                "Cannot split input into arguments: {}",
                register_0_comparison
            );
        };
        if arguments.len() != 3 {
            bail!("Unexpected arguments count: {}", arguments.len());
        }

        let register_to_compare = match &arguments[..2] {
            ["0", register] | [register, "0"] => register.parse::<usize>()?,
            _ => bail!("Unexpected arguments: {:?}", arguments),
        };
        if register_to_compare > 5 {
            bail!("Invalid register to compare: {}", register_to_compare);
        }

        Ok((index, register_to_compare))
    }
}
