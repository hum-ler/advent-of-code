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

    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<i32> {
        let program = input.parse::<Program>()?;

        match program.exec() {
            ExecResult::Loop(acc) => Ok(acc),
            ExecResult::Terminate(_) => Err(anyhow!("Unexpected termination")),
            ExecResult::Err(error) => Err(error),
        }
    }

    pub(super) fn part_2(input: &str) -> Result<i32> {
        let program = input.parse::<Program>()?;

        let potential_instruction_changes = program
            .instructions
            .iter()
            .enumerate()
            .filter_map(|(index, instruction)| match instruction {
                Instruction::Acc(_) => None,
                Instruction::Jmp(arg) => Some((index, Instruction::Nop(*arg))),
                Instruction::Nop(arg) => Some((index, Instruction::Jmp(*arg))),
            })
            .collect::<Vec<_>>();

        for (index, new_instruction) in potential_instruction_changes {
            let mut program = program.clone();
            program.instructions[index] = new_instruction;

            match program.exec() {
                ExecResult::Loop(_) => {}
                ExecResult::Terminate(acc) => return Ok(acc),
                ExecResult::Err(error) => return Err(error),
            }
        }

        Err(anyhow!("Cannot find suitable instruction change"))
    }

    #[derive(Clone, Copy)]
    enum Instruction {
        Acc(i32),
        Jmp(i32),
        Nop(i32),
    }

    impl FromStr for Instruction {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((op, arg)) = s.split_once(' ') else {
                bail!("Cannot split input into op and arg");
            };

            let arg = arg.trim_start_matches('+').parse()?;

            match op {
                "acc" => Ok(Self::Acc(arg)),
                "jmp" => Ok(Self::Jmp(arg)),
                "nop" => Ok(Self::Nop(arg)),
                _ => Err(anyhow!("Invalid op: {}", op)),
            }
        }
    }

    impl Instruction {
        fn exec(&self, acc: &mut i32, ip: &mut i32) {
            match self {
                Self::Acc(arg) => {
                    *acc += arg;
                    *ip += 1;
                }
                Self::Jmp(arg) => *ip += arg,
                Self::Nop(_) => *ip += 1,
            }
        }
    }

    enum ExecResult {
        Loop(i32),
        Terminate(i32),
        Err(anyhow::Error),
    }

    #[derive(Clone)]
    struct Program {
        instructions: Vec<Instruction>,
    }

    impl FromStr for Program {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let instructions = s
                .lines()
                .map(str::parse::<Instruction>)
                .collect::<Result<Vec<_>>>()?;

            Ok(Self { instructions })
        }
    }

    impl Program {
        fn exec(&self) -> ExecResult {
            let mut acc = 0;
            let mut ip = 0;
            let mut history = HashSet::new();

            while history.insert(ip) {
                if ip < 0 {
                    return ExecResult::Err(anyhow!("IP oob"));
                }

                if ip as usize >= self.instructions.len() {
                    return ExecResult::Terminate(acc);
                }

                self.instructions[ip as usize].exec(&mut acc, &mut ip);
            }

            ExecResult::Loop(acc)
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"nop +0
acc +1
jmp +4
acc +3
jmp -3
acc -99
acc +1
jmp -4
acc +6";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 5);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 8);
        }
    }
}
