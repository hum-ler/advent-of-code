use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let mut device = Device::try_from(input)?;

        device.run()?;

        Ok(device.registers[0])
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let mut device = Device::try_from(input)?;
        device.registers[0] = 1;

        device.run()?;

        Ok(device.registers[0])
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
                return Err(anyhow!("Invalid instruction: {}", value));
            };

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
                return Err(anyhow!("Invalid input (empty)"));
            }

            let Some(ip_register) = lines[0].strip_prefix("#ip ") else {
                return Err(anyhow!(
                    "Cannot extract IP register from input: {}",
                    lines[0]
                ));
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
        fn run(&mut self) -> Result<()> {
            while self.ip < self.program.len() {
                self.step()?;
            }

            Ok(())
        }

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
                _ => return Err(anyhow!("Invalid op: {}", instruction.op)),
            }

            Ok(())
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"#ip 0
seti 5 0 1
seti 6 0 2
addi 0 1 0
addr 1 2 3
setr 1 0 0
seti 8 0 4
seti 9 0 5";

            assert_eq!(part_1(input).unwrap(), 6);
        }
    }
}
