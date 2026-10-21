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

    use anyhow::{Context, Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<String> {
        // Chop the input into 14 parts, one for each model digit.
        //
        // For each digit, only the z register value is passed to the next digit (the other
        // registers are always reinitialised).
        //
        // Use backtracking to find the first legal sequence from left to right.

        let programs = parse_input_into_programs(input)?;

        first_legal_model_number(
            Default::default(),
            &(1..=9).rev().collect::<Vec<_>>(),
            &programs,
            &mut Default::default(),
        )
        .context("Cannot get largest model number")
    }

    pub(super) fn part_2(input: &str) -> Result<String> {
        let programs = parse_input_into_programs(input)?;

        first_legal_model_number(
            Default::default(),
            &(1..=9).collect::<Vec<_>>(),
            &programs,
            &mut Default::default(),
        )
        .context("Cannot get largest model number")
    }

    type Registers = [i64; 4];

    #[repr(usize)]
    #[derive(Clone, Copy)]
    enum Register {
        W = 0,
        X,
        Y,
        Z,
    }

    impl FromStr for Register {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            match s {
                "w" => Ok(Self::W),
                "x" => Ok(Self::X),
                "y" => Ok(Self::Y),
                "z" => Ok(Self::Z),
                _ => Err(anyhow!("Invalid register: {}", s)),
            }
        }
    }

    impl Register {
        fn read(&self, registers: &Registers) -> i64 {
            registers[*self as usize]
        }

        fn write(&self, registers: &mut Registers, value: i64) {
            registers[*self as usize] = value;
        }
    }

    enum Variable {
        Register(Register),
        Number(i64),
    }

    impl FromStr for Variable {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            match s.parse::<Register>() {
                Ok(register) => Ok(Self::Register(register)),
                Err(_) => Ok(Self::Number(s.parse()?)),
            }
        }
    }

    impl Variable {
        fn resolve(&self, registers: &Registers) -> i64 {
            match self {
                Self::Register(register) => register.read(registers),
                Self::Number(value) => *value,
            }
        }
    }

    enum Instruction {
        #[allow(dead_code)]
        Inp(Register),

        Add(Register, Variable),
        Mul(Register, Variable),
        Div(Register, Variable),
        Mod(Register, Variable),
        Eql(Register, Variable),
    }

    impl FromStr for Instruction {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            match s {
                s if s.starts_with("inp ") => {
                    let Some(register) = s.strip_prefix("inp ") else {
                        bail!("Cannot extract register from input: {}", s);
                    };

                    let register = register.parse()?;

                    Ok(Self::Inp(register))
                }
                s if s.starts_with("add ") => {
                    let Some((register, variable)) =
                        s.strip_prefix("add ").and_then(|s| s.split_once(' '))
                    else {
                        bail!("Cannot split input into register and variable: {}", s);
                    };

                    let register = register.parse()?;
                    let variable = variable.parse()?;

                    Ok(Self::Add(register, variable))
                }
                s if s.starts_with("mul ") => {
                    let Some((register, variable)) =
                        s.strip_prefix("mul ").and_then(|s| s.split_once(' '))
                    else {
                        bail!("Cannot split input into register and variable: {}", s);
                    };

                    let register = register.parse()?;
                    let variable = variable.parse()?;

                    Ok(Self::Mul(register, variable))
                }
                s if s.starts_with("div ") => {
                    let Some((register, variable)) =
                        s.strip_prefix("div ").and_then(|s| s.split_once(' '))
                    else {
                        bail!("Cannot split input into register and variable: {}", s);
                    };

                    let register = register.parse()?;
                    let variable = variable.parse()?;

                    Ok(Self::Div(register, variable))
                }
                s if s.starts_with("mod ") => {
                    let Some((register, variable)) =
                        s.strip_prefix("mod ").and_then(|s| s.split_once(' '))
                    else {
                        bail!("Cannot split input into register and variable: {}", s);
                    };

                    let register = register.parse()?;
                    let variable = variable.parse()?;

                    Ok(Self::Mod(register, variable))
                }
                s if s.starts_with("eql ") => {
                    let Some((register, variable)) =
                        s.strip_prefix("eql ").and_then(|s| s.split_once(' '))
                    else {
                        bail!("Cannot split input into register and variable: {}", s);
                    };

                    let register = register.parse()?;
                    let variable = variable.parse()?;

                    Ok(Self::Eql(register, variable))
                }
                _ => Err(anyhow!("Invalid instruction: {}", s)),
            }
        }
    }

    impl Instruction {
        fn exec(&self, registers: &mut Registers) {
            match self {
                Self::Inp(_) => {} // noop
                Self::Add(register, variable) => {
                    let value = register.read(registers) + variable.resolve(registers);

                    register.write(registers, value);
                }
                Self::Mul(register, variable) => {
                    let value = register.read(registers) * variable.resolve(registers);

                    register.write(registers, value);
                }
                Self::Div(register, variable) => {
                    // This will panic if variable resolves to 0.
                    let value = register.read(registers) / variable.resolve(registers);

                    register.write(registers, value);
                }
                Self::Mod(register, variable) => {
                    // This will panic if variable resolves to 0.
                    let value = register.read(registers) % variable.resolve(registers);

                    register.write(registers, value);
                }
                Self::Eql(register, variable) => {
                    if register.read(registers) == variable.resolve(registers) {
                        register.write(registers, 1);
                    } else {
                        register.write(registers, 0);
                    }
                }
            }
        }
    }

    fn parse_input_into_programs(input: &str) -> Result<[Vec<Instruction>; 14]> {
        input
            .split_terminator("inp w\n")
            .filter(|token| !token.is_empty())
            .map(|token| {
                std::iter::once("inp w")
                    .chain(token.lines())
                    .map(str::parse::<Instruction>)
                    .collect::<Result<Vec<_>>>()
            })
            .collect::<Result<Vec<_>>>()?
            .try_into()
            .map_err(|v: Vec<_>| anyhow!("Cannot convert vec to array (len: {})", v.len()))
    }

    #[derive(Clone, Copy, Default, Eq, Hash, PartialEq)]
    struct State {
        index: usize,
        prev_z: i64,
    }

    /// Finds the first legal 14-digit model number made up of elements from `legal_digits`.
    fn first_legal_model_number(
        state: State,
        legal_digits: &[u8],
        programs: &[Vec<Instruction>],
        drop_cache: &mut HashSet<State>,
    ) -> Option<String> {
        if drop_cache.contains(&state) {
            return None;
        }

        for digit in legal_digits {
            // Run the program for that index.
            let mut registers: Registers = Default::default();
            Register::W.write(&mut registers, *digit as i64);
            Register::Z.write(&mut registers, state.prev_z);

            programs[state.index]
                .iter()
                .for_each(|instruction| instruction.exec(&mut registers));

            // Check for termination.
            if state.index == 13 {
                if Register::Z.read(&registers) == 0 {
                    return Some(digit.to_string());
                } else {
                    continue;
                }
            }

            // Find following digits.
            let state = State {
                index: state.index + 1,
                prev_z: Register::Z.read(&registers),
            };

            if let Some(found) = first_legal_model_number(state, legal_digits, programs, drop_cache)
                .map(|found| format!("{}{}", digit, found))
            {
                return Some(found);
            }
        }

        // Nothing found.
        drop_cache.insert(state);

        None
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_1_a() {
            let mut registers: Registers = Default::default();
            Register::X.write(&mut registers, 9);
            Instruction::Inp(Register::X).exec(&mut registers); // noop
            Instruction::Mul(Register::X, Variable::Number(-1)).exec(&mut registers);

            assert_eq!(Register::X.read(&registers), -9);
        }

        #[test]
        fn test_1_b() {
            let mut registers: Registers = Default::default();
            Register::Z.write(&mut registers, 3);
            Register::X.write(&mut registers, 9);
            Instruction::Inp(Register::Z).exec(&mut registers); // noop
            Instruction::Inp(Register::X).exec(&mut registers); // noop
            Instruction::Mul(Register::Z, Variable::Number(3)).exec(&mut registers);
            Instruction::Eql(Register::Z, Variable::Register(Register::X)).exec(&mut registers);

            assert_eq!(registers[Register::Z as usize], 1);

            let mut registers: Registers = Default::default();
            Register::Z.write(&mut registers, -3);
            Register::X.write(&mut registers, 9);
            Instruction::Inp(Register::Z).exec(&mut registers); // noop
            Instruction::Inp(Register::X).exec(&mut registers); // noop
            Instruction::Mul(Register::Z, Variable::Number(3)).exec(&mut registers);
            Instruction::Eql(Register::Z, Variable::Register(Register::X)).exec(&mut registers);

            assert_eq!(Register::Z.read(&registers), 0);
        }

        #[test]
        fn test_1_c() {
            let program = "inp w
add z w
mod z 2
div w 2
add y w
mod y 2
div w 2
add x w
mod x 2
div w 2
mod w 2";

            let program = program
                .lines()
                .skip(1)
                .map(str::parse::<Instruction>)
                .collect::<Result<Vec<_>>>()
                .unwrap();

            for input in 0..20 {
                let mut registers: Registers = Default::default();
                Register::W.write(&mut registers, input);

                for instruction in &program {
                    instruction.exec(&mut registers);
                }

                assert_eq!(Register::Z.read(&registers), input & 1);
                assert_eq!(Register::Y.read(&registers), (input & 2) >> 1);
                assert_eq!(Register::X.read(&registers), (input & 4) >> 2);
                assert_eq!(Register::W.read(&registers), (input & 8) >> 3);
            }
        }
    }
}
