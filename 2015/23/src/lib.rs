use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{collections::HashMap, str::FromStr};

    use anyhow::{Context, Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let mut computer = input.parse::<Computer>()?;

        computer.run();

        computer
            .registers
            .get(REGISTER_B)
            .copied()
            .context("Cannot get value of register b")
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let mut computer = input.parse::<Computer>()?;
        computer.registers.entry(REGISTER_A).or_insert(1);

        computer.run();

        computer
            .registers
            .get(REGISTER_B)
            .copied()
            .context("Cannot get value of register b")
    }

    const REGISTER_A: &str = "a";
    const REGISTER_B: &str = "b";

    #[derive(Debug, Default)]
    struct Computer {
        registers: HashMap<&'static str, u32>,
        instructions: Vec<Instruction>,
        ip: isize,
    }

    impl FromStr for Computer {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let instructions = s.lines().map(str::parse).collect::<Result<Vec<_>>>()?;

            Ok(Self {
                instructions,
                ..Default::default()
            })
        }
    }

    impl Computer {
        fn run(&mut self) {
            while self.ip >= 0 && (self.ip as usize) < self.instructions.len() {
                self.instructions[self.ip as usize].exec(&mut self.registers, &mut self.ip);
            }
        }
    }

    #[derive(Debug)]
    enum Instruction {
        Hlf(&'static str),
        Tpl(&'static str),
        Inc(&'static str),
        Jmp(isize),
        Jie(&'static str, isize),
        Jio(&'static str, isize),
    }

    impl FromStr for Instruction {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            if s.starts_with("hlf ") {
                return match s.strip_prefix("hlf ") {
                    Some(REGISTER_A) => Ok(Self::Hlf(REGISTER_A)),
                    Some(REGISTER_B) => Ok(Self::Hlf(REGISTER_B)),
                    _ => Err(anyhow!("Cannot extract or invalid register: {}", s)),
                };
            }
            if s.starts_with("tpl ") {
                return match s.strip_prefix("tpl ") {
                    Some(REGISTER_A) => Ok(Self::Tpl(REGISTER_A)),
                    Some(REGISTER_B) => Ok(Self::Tpl(REGISTER_B)),
                    _ => Err(anyhow!("Cannot extract or invalid register: {}", s)),
                };
            }
            if s.starts_with("inc ") {
                return match s.strip_prefix("inc ") {
                    Some(REGISTER_A) => Ok(Self::Inc(REGISTER_A)),
                    Some(REGISTER_B) => Ok(Self::Inc(REGISTER_B)),
                    _ => Err(anyhow!("Cannot extract or invalid register: {}", s)),
                };
            }
            if s.starts_with("jmp ") {
                let Some(offset) = s.strip_prefix("jmp ").map(|s| s.parse()) else {
                    bail!("Cannot extract offset: {}", s);
                };

                return Ok(Self::Jmp(offset?));
            }
            if s.starts_with("jie ") {
                let Some((register, offset)) =
                    s.strip_prefix("jie ").and_then(|s| s.split_once(", "))
                else {
                    bail!("Cannot split input into register and offset: {}", s);
                };

                let offset = offset.parse()?;

                return match register {
                    REGISTER_A => Ok(Self::Jie(REGISTER_A, offset)),
                    REGISTER_B => Ok(Self::Jie(REGISTER_B, offset)),
                    _ => Err(anyhow!("Invalid register: {}", register)),
                };
            }
            if s.starts_with("jio ") {
                let Some((register, offset)) =
                    s.strip_prefix("jio ").and_then(|s| s.split_once(", "))
                else {
                    bail!("Cannot split input into register and offset: {}", s);
                };

                let offset = offset.parse()?;

                return match register {
                    REGISTER_A => Ok(Self::Jio(REGISTER_A, offset)),
                    REGISTER_B => Ok(Self::Jio(REGISTER_B, offset)),
                    _ => Err(anyhow!("Invalid register: {}", register)),
                };
            }

            Err(anyhow!("Invalid instruction: {}", s))
        }
    }

    impl Instruction {
        fn exec(&self, registers: &mut HashMap<&str, u32>, ip: &mut isize) {
            match self {
                Instruction::Hlf(register) => {
                    *registers.entry(register).or_default() /= 2;
                    *ip += 1;
                }
                Instruction::Tpl(register) => {
                    *registers.entry(register).or_default() *= 3;
                    *ip += 1;
                }
                Instruction::Inc(register) => {
                    *registers.entry(register).or_default() += 1;
                    *ip += 1;
                }
                Instruction::Jmp(offset) => *ip += offset,
                Instruction::Jie(register, offset) => {
                    if *registers.entry(register).or_default() & 1 == 0 {
                        *ip += offset;
                    } else {
                        *ip += 1;
                    }
                }
                Instruction::Jio(register, offset) => {
                    if *registers.entry(register).or_default() == 1 {
                        *ip += offset;
                    } else {
                        *ip += 1;
                    }
                }
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"inc a
jio a, +2
tpl a
inc a";

            let mut computer = input.parse::<Computer>().unwrap();
            computer.run();

            assert_eq!(computer.registers[REGISTER_A], 2);
        }
    }
}
