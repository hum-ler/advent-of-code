use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::str::FromStr;

    use anyhow::{Context, Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<String> {
        let (mut stacks, instructions) = parse_input_into_stacks_and_instructions(input)?;

        instructions
            .iter()
            .try_for_each(|instruction| stacks.move_singular_crates(instruction))?;

        stacks.print_tops()
    }

    pub(super) fn part_2(input: &str) -> Result<String> {
        let (mut stacks, instructions) = parse_input_into_stacks_and_instructions(input)?;

        instructions
            .iter()
            .try_for_each(|instruction| stacks.move_multiple_crates(instruction))?;

        stacks.print_tops()
    }

    struct Stacks {
        stacks: Vec<Vec<char>>,
    }

    impl FromStr for Stacks {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let lines = s.lines().rev().collect::<Vec<_>>();
            if lines.len() < 2 {
                bail!("Input must consist of at least some crates and the stack labels");
            }

            let mut stacks = vec![Vec::<char>::new(); Self::parse_stack_count(lines[0])?];
            for level in &lines[1..] {
                stacks = Self::parse_and_push_crates(level, stacks)?;
            }

            Ok(Stacks { stacks })
        }
    }

    impl Stacks {
        /// Determines the num of stacks from the input.
        fn parse_stack_count(input: &str) -> Result<usize> {
            // The input and example only do stack counts of 3 or 9.
            if input.starts_with(" 1   2   3   4   5   6   7   8   9") {
                Ok(9)
            } else if input.starts_with(" 1   2   3") {
                Ok(3)
            } else {
                Err(anyhow!("Cannot detect stack count"))
            }
        }

        /// Parses the input for a single level, pushing the crates into the right stacks.
        fn parse_and_push_crates(
            input: &str,
            mut stacks: Vec<Vec<char>>,
        ) -> Result<Vec<Vec<char>>> {
            for (index, ch) in input.chars().skip(1).step_by(4).enumerate() {
                if ch == ' ' {
                    continue;
                }

                if !ch.is_uppercase() {
                    bail!("Invalid crate: {}", ch);
                }

                if index > stacks.len() - 1 {
                    bail!("Index out of bounds: stack {}, crate {}", index, ch);
                }

                stacks[index].push(ch);
            }

            Ok(stacks)
        }

        /// Moves crates (one at a time) from one stack to another, based on the given instruction.
        fn move_singular_crates(&mut self, instruction: &Instruction) -> Result<()> {
            if instruction.from > self.stacks.len() - 1 || instruction.to > self.stacks.len() - 1 {
                bail!(
                    "Invalid stack index: from {}, to {}",
                    instruction.from,
                    instruction.to
                );
            }

            if instruction.quantity > self.stacks[instruction.from].len() {
                bail!(
                    "Attempt to move more crates than available: from {}, quantity {}",
                    instruction.from,
                    instruction.quantity
                );
            }

            let from_len = self.stacks[instruction.from].len();
            let mut temp_stack =
                self.stacks[instruction.from].split_off(from_len - instruction.quantity);
            temp_stack.reverse();
            self.stacks[instruction.to].extend(temp_stack);

            Ok(())
        }

        /// Moves crates (n at a time) from one stack to another, based on the given instruction.
        fn move_multiple_crates(&mut self, instruction: &Instruction) -> Result<()> {
            if instruction.from > self.stacks.len() - 1 || instruction.to > self.stacks.len() - 1 {
                bail!(
                    "Invalid stack index: from {}, to {}",
                    instruction.from,
                    instruction.to
                );
            }

            if instruction.quantity > self.stacks[instruction.from].len() {
                bail!(
                    "Attempt to move more crates than available: from {}, quantity {}",
                    instruction.from,
                    instruction.quantity
                );
            }

            let from_len = self.stacks[instruction.from].len();
            let temp_stack =
                self.stacks[instruction.from].split_off(from_len - instruction.quantity);
            self.stacks[instruction.to].extend(temp_stack);

            Ok(())
        }

        /// Prints the top crates of every stack.
        ///
        /// If any stack is empty, an Err will be thrown.
        fn print_tops(&self) -> Result<String> {
            self.stacks
                .iter()
                .map(|stack| {
                    if stack.is_empty() {
                        Err(anyhow!("Attempt to print an empty stack"))
                    } else {
                        stack.last().copied().context("Cannot copy top crate")
                    }
                })
                .collect()
        }
    }

    /// An instruction to move crates from one stack to another.
    ///
    /// Stacks are indexed from 0.
    struct Instruction {
        quantity: usize,
        from: usize,
        to: usize,
    }

    impl FromStr for Instruction {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((quantity, from_to)) =
                s.strip_prefix("move ").and_then(|s| s.split_once(" from "))
            else {
                bail!("Cannot split input into quantity and from-to: {}", s);
            };

            let quantity = quantity.parse()?;

            let Some((from, to)) = from_to.split_once(" to ") else {
                bail!("Cannot split input into from and to: {}", from_to);
            };

            let from = from.parse::<usize>()?;
            let to = to.parse::<usize>()?;

            let from = from
                .checked_sub(1)
                .context("Underflow when subtraction from")?;
            let to = to.checked_sub(1).context("Underflow when subtracting to")?;

            Ok(Instruction { quantity, from, to })
        }
    }

    fn parse_input_into_stacks_and_instructions(input: &str) -> Result<(Stacks, Vec<Instruction>)> {
        let Some((stacks, instructions)) = input.split_once("\n\n") else {
            bail!("Cannot split input into stacks and instructions: {}", input);
        };

        let stacks = stacks.parse()?;

        let instructions = instructions
            .lines()
            .map(str::parse)
            .collect::<Result<Vec<_>>>()?;

        Ok((stacks, instructions))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"    [D]
[N] [C]
[Z] [M] [P]
 1   2   3

move 1 from 2 to 1
move 3 from 1 to 3
move 2 from 2 to 1
move 1 from 1 to 2";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), "CMZ");
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), "MCD");
        }
    }
}
