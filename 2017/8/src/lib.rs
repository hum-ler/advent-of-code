use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{cmp::max, collections::HashMap};

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<i32> {
        let instructions = input
            .lines()
            .map(Instruction::try_from)
            .collect::<Result<Vec<_>>>()?;

        let mut registers = HashMap::new();
        instructions.into_iter().for_each(|instruction| {
            instruction.exec(&mut registers);
        });

        registers
            .into_values()
            .max()
            .ok_or(anyhow!("Cannot find max register value"))
    }

    pub(super) fn part_2(input: &str) -> Result<i32> {
        let instructions = input
            .lines()
            .map(Instruction::try_from)
            .collect::<Result<Vec<_>>>()?;

        let mut registers = HashMap::new();
        let highest_value_held = instructions.into_iter().fold(None, |acc, instruction| {
            max(acc, instruction.exec(&mut registers))
        });

        highest_value_held.ok_or(anyhow!("Cannot find highest register value held"))
    }

    enum Condition<'a> {
        EqualsTo(&'a str, i32),
        NotEqualsTo(&'a str, i32),
        GreaterThan(&'a str, i32),
        GreaterThanOrEqualsTo(&'a str, i32),
        LessThan(&'a str, i32),
        LessThanOrEqualsTo(&'a str, i32),
    }

    impl<'a> TryFrom<&'a str> for Condition<'a> {
        type Error = anyhow::Error;

        fn try_from(value: &'a str) -> std::result::Result<Self, Self::Error> {
            let tokens = value.split_whitespace().collect::<Vec<_>>();
            if tokens.len() != 3 {
                return Err(anyhow!("Cannot split input: {}", value));
            }

            let operand = tokens[2].parse::<i32>()?;

            match tokens[1] {
                "==" => Ok(Self::EqualsTo(tokens[0], operand)),
                "!=" => Ok(Self::NotEqualsTo(tokens[0], operand)),
                ">" => Ok(Self::GreaterThan(tokens[0], operand)),
                ">=" => Ok(Self::GreaterThanOrEqualsTo(tokens[0], operand)),
                "<" => Ok(Self::LessThan(tokens[0], operand)),
                "<=" => Ok(Self::LessThanOrEqualsTo(tokens[0], operand)),
                _ => Err(anyhow!("Invalid operator: {}", tokens[1])),
            }
        }
    }

    impl<'a> Condition<'a> {
        fn eval(&self, registers: &mut HashMap<&'a str, i32>) -> bool {
            match self {
                Self::EqualsTo(register, operand) => {
                    *registers.entry(register).or_default() == *operand
                }
                Self::NotEqualsTo(register, operand) => {
                    *registers.entry(register).or_default() != *operand
                }
                Self::GreaterThan(register, operand) => {
                    *registers.entry(register).or_default() > *operand
                }
                Self::GreaterThanOrEqualsTo(register, operand) => {
                    *registers.entry(register).or_default() >= *operand
                }
                Self::LessThan(register, operand) => {
                    *registers.entry(register).or_default() < *operand
                }
                Self::LessThanOrEqualsTo(register, operand) => {
                    *registers.entry(register).or_default() <= *operand
                }
            }
        }
    }

    enum Instruction<'a> {
        Inc {
            register: &'a str,
            operand: i32,
            condition: Condition<'a>,
        },
        Dec {
            register: &'a str,
            operand: i32,
            condition: Condition<'a>,
        },
    }

    impl<'a> TryFrom<&'a str> for Instruction<'a> {
        type Error = anyhow::Error;

        fn try_from(value: &'a str) -> std::result::Result<Self, Self::Error> {
            let Some((action, condition)) = value.split_once(" if ") else {
                return Err(anyhow!(
                    "Cannot split input into action and condition: {}",
                    value
                ));
            };

            let tokens = action.split_whitespace().collect::<Vec<_>>();
            if tokens.len() != 3 {
                return Err(anyhow!("Cannot split action: {}", action));
            }

            let operand = tokens[2].parse::<i32>()?;
            let condition = condition.try_into()?;

            match tokens[1] {
                "inc" => Ok(Self::Inc {
                    register: tokens[0],
                    operand,
                    condition,
                }),
                "dec" => Ok(Self::Dec {
                    register: tokens[0],
                    operand,
                    condition,
                }),
                _ => Err(anyhow!("Invalid operator: {}", tokens[1])),
            }
        }
    }

    impl<'a> Instruction<'a> {
        /// Executes the [Instruction].
        ///
        /// Returns the new register value if it has been updated.
        fn exec(&self, registers: &mut HashMap<&'a str, i32>) -> Option<i32> {
            match self {
                Self::Inc {
                    register,
                    operand,
                    condition,
                } => (*operand != 0 && condition.eval(registers)).then(|| {
                    let entry = registers.entry(register).or_default();

                    *entry += operand;

                    *entry
                }),
                Self::Dec {
                    register,
                    operand,
                    condition,
                } => (*operand != 0 && condition.eval(registers)).then(|| {
                    let entry = registers.entry(register).or_default();

                    *entry -= operand;

                    *entry
                }),
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"b inc 5 if a > 1
a inc 1 if b < 5
c dec -10 if a >= 1
c inc -20 if c == 10";

            assert_eq!(part_1(input).unwrap(), 1);
        }

        #[test]
        fn example_2() {
            let input = r"b inc 5 if a > 1
a inc 1 if b < 5
c dec -10 if a >= 1
c inc -20 if c == 10";

            assert_eq!(part_2(input).unwrap(), 10);
        }
    }
}
