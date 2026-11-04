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

    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        Program::try_from(input)?.count_mul()
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        // See https://www.reddit.com/r/adventofcode/comments/7lms6p/2017_day_23_solutions.
        //
        // The real difficulty is in recognising that after setting up register b, the repeating
        // chunk of instructions is actually a (non-)primality check.

        let mut program = Program::try_from(input)?;
        program.registers.entry("a").or_insert(1);

        // Run the program until b is initialised.
        program.run(6)?;

        if !program.registers.contains_key("b") {
            bail!("Cannot get value of register b");
        }

        let b = u64::try_from(program.registers["b"])?;

        Ok(std::iter::successors(Some(b), |b| b.checked_add(17))
            .take(1001)
            .filter(|b| !primal::is_prime(*b))
            .count())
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
                bail!("Invalid input: {}", value);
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
                    bail!("Invalid instruction: {:?}", self);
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
        /// Runs the [Program] until it exits normally, or up to `steps` [Instruction]s.
        ///
        /// Does not reset [Program::ip] or [Program::registers].
        ///
        /// Set `steps` to 1 to execute a single [Instruction] at a time.
        fn run(&mut self, mut steps: usize) -> Result<()> {
            while steps > 0 && self.ip >= 0 && self.ip < self.instructions.len() as isize {
                self.instructions[self.ip as usize].exec(&mut self.registers, &mut self.ip)?;

                steps -= 1;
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
