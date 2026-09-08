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

    use anyhow::{Context, Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<String> {
        let mut computer = input.parse::<Computer>()?;

        computer.run()?;

        Ok(computer.output())
    }

    pub(super) fn part_2(input: &str) -> Result<u64> {
        // At a high level, the program does the following:
        //   do
        //     B = A & 7, extract last octal digit from A into B
        //     manipulate B, C based on A, B and C values
        //     A = A >> 3, drop last octal digit from A
        //     output B & 7
        //   while A != 0, i.e. A has octal digits left
        //
        // Note that the program processes the octal digits from right to left, which leads to the
        // output from left to right. To make it easier for us, however, we test for correct output
        // from right to left, which means we build a possible A value from left to right. At the
        // base case, A is a single octal digit except 0.
        //
        // Registers B and C are always overwritten in each loop.
        //
        // The solution should also work for the example because it is just:
        //   do
        //     A = A >> 3
        //     output A & 7
        //   while A != 0

        let mut computer = input.parse::<Computer>()?;

        min_seed_for_program_dup(&mut computer)
    }

    struct Computer {
        registers_init: [u64; 3],
        registers: [u64; 3],
        ip: usize,
        program: Vec<u64>,
        output: Vec<u64>,
    }

    impl std::str::FromStr for Computer {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let lines = s.lines().collect::<Vec<_>>();
            if lines.len() != 5 {
                bail!("Invalid input: {}", s);
            }

            let Some(register_0) = lines[0].strip_prefix("Register A: ") else {
                bail!("Cannot extract register A from input: {}", lines[0]);
            };
            let Some(register_1) = lines[1].strip_prefix("Register B: ") else {
                bail!("Cannot extract register B from input: {}", lines[1]);
            };
            let Some(register_2) = lines[2].strip_prefix("Register C: ") else {
                bail!("Cannot extract register C from input: {}", lines[2]);
            };

            let register_0 = register_0.parse()?;
            let register_1 = register_1.parse()?;
            let register_2 = register_2.parse()?;
            let registers = [register_0, register_1, register_2];

            let Some(program) = lines[4].strip_prefix("Program: ") else {
                bail!("Invalid program: {}", lines[4]);
            };

            let program = program
                .split_terminator(',')
                .map(str::parse)
                .collect::<Result<Vec<_>, _>>()?;
            if program.is_empty() {
                bail!("Program is empty");
            }

            Ok(Self {
                registers_init: registers,
                registers,
                ip: 0,
                program,
                output: Default::default(),
            })
        }
    }

    impl Computer {
        /// Executes the next instruction in [Computer::program].
        fn step(&mut self) -> Result<()> {
            if self.ip >= self.program.len() {
                return Ok(());
            }

            match self.program[self.ip] {
                // adv
                0 => self.registers[0] /= 1 << self.combo_operand()?,

                // bxl
                1 => self.registers[1] ^= self.literal_operand()?,

                // bst
                2 => self.registers[1] = self.combo_operand()? & 7,

                // jnz
                3 => {
                    if self.registers[0] != 0 {
                        self.ip = self.literal_operand()? as usize;

                        return Ok(());
                    }
                }

                // bxc
                4 => self.registers[1] ^= self.registers[2],

                // out
                5 => self.output.push(self.combo_operand()? & 7),

                // bdv
                6 => self.registers[1] = self.registers[0] / (1 << self.combo_operand()?),

                // cdv
                7 => self.registers[2] = self.registers[0] / (1 << self.combo_operand()?),

                _ => bail!("Invalid opcode: {}", self.program[self.ip]),
            }

            self.ip += 2;

            Ok(())
        }

        fn literal_operand(&self) -> Result<u64> {
            (self.ip + 1 < self.program.len())
                .then_some(self.program[self.ip + 1])
                .context("OOB when retrieving literal operand")
        }

        fn combo_operand(&self) -> Result<u64> {
            if self.ip + 1 >= self.program.len() {
                bail!("OOB when retrieving combo operand");
            }

            match self.program[self.ip + 1] {
                0..=3 => Ok(self.program[self.ip + 1]),
                4 => Ok(self.registers[0]),
                5 => Ok(self.registers[1]),
                6 => Ok(self.registers[2]),
                _ => Err(anyhow!(
                    "Invalid combo operand: {}",
                    self.program[self.ip + 1]
                )),
            }
        }

        /// Resets the [Computer] to its initial state.
        fn reset(&mut self) {
            self.registers = self.registers_init;
            self.ip = 0;
            self.output.clear();
        }

        /// Runs [Computer::program] in its entirety.
        fn run(&mut self) -> Result<()> {
            while self.ip < self.program.len() {
                self.step()?;
            }

            Ok(())
        }

        /// Prints the output as a comma-delimited String.
        fn output(&self) -> String {
            self.output
                .iter()
                .map(u64::to_string)
                .collect::<Vec<_>>()
                .join(",")
        }
    }

    /// Finds the smallest seed for Register A that outputs a copy of the program itself.
    fn min_seed_for_program_dup(computer: &mut Computer) -> Result<u64> {
        let mut seeds_for_program_dup = HashSet::new();

        let mut stack = Vec::from([1, 2, 3, 4, 5, 6, 7]);

        while let Some(init_a) = stack.pop() {
            computer.reset();
            computer.registers[0] = init_a;

            computer.run()?;

            if computer.program.ends_with(&computer.output) {
                if computer.program.len() == computer.output.len() {
                    seeds_for_program_dup.insert(init_a);

                    continue;
                }

                let init_a_with_next_oct_digit =
                    (0..=7).map(|digit| init_a << 3 | digit).collect::<Vec<_>>();

                stack.extend(init_a_with_next_oct_digit);
            }
        }

        seeds_for_program_dup
            .into_iter()
            .min()
            .context("Cannot find min seed for copying program")
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = "Register A: 729
Register B: 0
Register C: 0

Program: 0,1,5,4,3,0";

            assert_eq!(part_1(input).unwrap(), "4,6,3,5,6,3,5,2,1,0");
        }

        #[test]
        fn example_2() {
            let input = "Register A: 2024
Register B: 0
Register C: 0

Program: 0,3,5,4,3,0";

            assert_eq!(part_2(input).unwrap(), 117440);
        }
    }
}
