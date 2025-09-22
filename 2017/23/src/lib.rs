use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::HashMap;

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        Program::try_from(input)?.count_mul()
    }

    pub(super) fn part_2(input: &str) -> Result<i64> {
        let mut program = Program::try_from(input)?;
        program.registers.entry("a").or_insert(1);

        program.run()?;

        program
            .registers
            .get("h")
            .copied()
            .ok_or(anyhow!("Cannot get value of register h"))
    }

    type Registers<'a> = HashMap<&'a str, i64>;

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
        Set(Argument<'a>, Argument<'a>),
        Sub(Argument<'a>, Argument<'a>),
        Mul(Argument<'a>, Argument<'a>),
        Jnz(Argument<'a>, Argument<'a>),
    }

    impl<'a> TryFrom<&'a str> for Instruction<'a> {
        type Error = anyhow::Error;

        fn try_from(value: &'a str) -> std::result::Result<Self, Self::Error> {
            let tokens = value.split_whitespace().collect::<Vec<_>>();
            if tokens.len() != 3 {
                return Err(anyhow!("Invalid input: {}", value));
            }

            let argument_1 = tokens[1].into();
            let argument_2 = tokens[2].into();

            match tokens[0] {
                "set" => Ok(Self::Set(argument_1, argument_2)),
                "sub" => Ok(Self::Sub(argument_1, argument_2)),
                "mul" => Ok(Self::Mul(argument_1, argument_2)),
                "jnz" => Ok(Self::Jnz(argument_1, argument_2)),
                _ => Err(anyhow!("Invalid instruction: {}", tokens[0])),
            }
        }
    }

    impl<'a> Instruction<'a> {
        fn exec(&self, registers: &mut Registers<'a>, ip: &mut isize) -> Result<()> {
            match self {
                Self::Set(Argument::Register(register), argument) => {
                    *registers.entry(*register).or_default() = argument.resolve(registers);
                    *ip += 1;
                }
                Self::Sub(Argument::Register(register), argument) => {
                    *registers.entry(*register).or_default() -= argument.resolve(registers);
                    *ip += 1;
                }
                Self::Mul(Argument::Register(register), argument) => {
                    *registers.entry(*register).or_default() *= argument.resolve(registers);
                    *ip += 1;
                }
                Self::Jnz(argument_1, argument_2) => {
                    if argument_1.resolve(registers) != 0 {
                        *ip += argument_2.resolve(registers) as isize;
                    } else {
                        *ip += 1;
                    }
                }
                Self::Set(..) | Self::Sub(..) | Self::Mul(..) => {
                    return Err(anyhow!("Invalid instruction: {:?}", self));
                }
            }

            Ok(())
        }
    }

    #[derive(Default)]
    struct Program<'a> {
        registers: Registers<'a>,
        instructions: Vec<Instruction<'a>>,
        ip: isize,
    }

    impl<'a> TryFrom<&'a str> for Program<'a> {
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

    impl Program<'_> {
        fn run(&mut self) -> Result<()> {
            while self.ip >= 0 && self.ip < self.instructions.len() as isize {
                self.instructions[self.ip as usize].exec(&mut self.registers, &mut self.ip)?;
            }

            Ok(())
        }

        fn count_mul(&mut self) -> Result<u32> {
            let mut muls = 0;
            while self.ip >= 0 && self.ip < self.instructions.len() as isize {
                let instruction = self.instructions[self.ip as usize];
                if matches!(instruction, Instruction::Mul(..)) {
                    muls += 1;
                }

                instruction.exec(&mut self.registers, &mut self.ip)?;
            }

            Ok(muls)
        }
    }
}
