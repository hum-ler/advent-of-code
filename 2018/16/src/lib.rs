use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{array, collections::HashSet, str::FromStr};

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let (op_tests, _) = parse_input_into_op_tests_and_program(input)?;

        Ok(op_tests
            .into_iter()
            .map(|op_test| {
                OPS.into_iter()
                    .filter(|op| {
                        let mut test = op_test.before;

                        op(&op_test.instruction, &mut test);

                        test == op_test.after
                    })
                    .count()
            })
            .filter(|count| *count >= 3)
            .count())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let (op_tests, program) = parse_input_into_op_tests_and_program(input)?;

        let ops = deduce_opcodes(&op_tests, &OPS);

        let mut registers = Registers::default();
        for instruction in program {
            ops[instruction[0]](&instruction, &mut registers);
        }

        Ok(registers[0])
    }

    /// Opcode, followed by 3 arguments.
    type Instruction = [usize; 4];

    type Registers = [usize; 4];

    const OPS_SIZE: usize = 16;

    /// Set of every op.
    const OPS: [fn(&Instruction, &mut Registers); OPS_SIZE] = [
        addr, addi, mulr, muli, banr, bani, borr, bori, setr, seti, gtir, gtri, gtrr, eqir, eqri,
        eqrr,
    ];

    fn addr(instruction: &Instruction, registers: &mut Registers) {
        registers[instruction[3]] = registers[instruction[1]] + registers[instruction[2]];
    }

    fn addi(instruction: &Instruction, registers: &mut Registers) {
        registers[instruction[3]] = registers[instruction[1]] + instruction[2];
    }

    fn mulr(instruction: &Instruction, registers: &mut Registers) {
        registers[instruction[3]] = registers[instruction[1]] * registers[instruction[2]];
    }

    fn muli(instruction: &Instruction, registers: &mut Registers) {
        registers[instruction[3]] = registers[instruction[1]] * instruction[2];
    }

    fn banr(instruction: &Instruction, registers: &mut Registers) {
        registers[instruction[3]] = registers[instruction[1]] & registers[instruction[2]];
    }

    fn bani(instruction: &Instruction, registers: &mut Registers) {
        registers[instruction[3]] = registers[instruction[1]] & instruction[2];
    }

    fn borr(instruction: &Instruction, registers: &mut Registers) {
        registers[instruction[3]] = registers[instruction[1]] | registers[instruction[2]];
    }

    fn bori(instruction: &Instruction, registers: &mut Registers) {
        registers[instruction[3]] = registers[instruction[1]] | instruction[2];
    }

    fn setr(instruction: &Instruction, registers: &mut Registers) {
        registers[instruction[3]] = registers[instruction[1]];
    }

    fn seti(instruction: &Instruction, registers: &mut Registers) {
        registers[instruction[3]] = instruction[1];
    }

    fn gtir(instruction: &Instruction, registers: &mut Registers) {
        registers[instruction[3]] = (instruction[1] > registers[instruction[2]]) as usize;
    }

    fn gtri(instruction: &Instruction, registers: &mut Registers) {
        registers[instruction[3]] = (registers[instruction[1]] > instruction[2]) as usize;
    }

    fn gtrr(instruction: &Instruction, registers: &mut Registers) {
        registers[instruction[3]] =
            (registers[instruction[1]] > registers[instruction[2]]) as usize;
    }

    fn eqir(instruction: &Instruction, registers: &mut Registers) {
        registers[instruction[3]] = (instruction[1] == registers[instruction[2]]) as usize;
    }

    fn eqri(instruction: &Instruction, registers: &mut Registers) {
        registers[instruction[3]] = (registers[instruction[1]] == instruction[2]) as usize;
    }

    fn eqrr(instruction: &Instruction, registers: &mut Registers) {
        registers[instruction[3]] =
            (registers[instruction[1]] == registers[instruction[2]]) as usize;
    }

    struct OpTest {
        instruction: Instruction,
        before: Registers,
        after: Registers,
    }

    impl FromStr for OpTest {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let lines = s.lines().collect::<Vec<_>>();
            if lines.len() != 3 {
                return Err(anyhow!("Invalid op test: {}", s));
            }

            let Some(before) = lines[0]
                .strip_prefix("Before: [")
                .and_then(|s| s.strip_suffix(']'))
                .map(|s| {
                    s.split_terminator(", ")
                        .map(str::parse::<usize>)
                        .collect::<Result<Vec<_>, _>>()
                })
            else {
                return Err(anyhow!(
                    "Cannot split input into before registers: {}",
                    lines[0]
                ));
            };
            let before = vec_to_array_4(before?)?;

            let instruction = vec_to_array_4(
                lines[1]
                    .split_whitespace()
                    .map(str::parse)
                    .collect::<Result<Vec<_>, _>>()?,
            )?;

            let Some(after) = lines[2]
                .strip_prefix("After:  [")
                .and_then(|s| s.strip_suffix(']'))
                .map(|s| {
                    s.split_terminator(", ")
                        .map(str::parse::<usize>)
                        .collect::<Result<Vec<_>, _>>()
                })
            else {
                return Err(anyhow!(
                    "Cannot split input into after registers: {}",
                    lines[2]
                ));
            };
            let after = vec_to_array_4(after?)?;

            Ok(Self {
                instruction,
                before,
                after,
            })
        }
    }

    fn parse_input_into_op_tests_and_program(
        input: &str,
    ) -> Result<(Vec<OpTest>, Vec<Instruction>)> {
        let (op_tests, program) = if input.contains("\n\n\n\n") {
            input.split_once("\n\n\n\n").ok_or(anyhow!(
                "Cannot split input into op tests and program: {}",
                input
            ))?
        } else {
            (input, "")
        };

        let op_tests = op_tests
            .split_terminator("\n\n")
            .map(str::parse)
            .collect::<Result<Vec<_>>>()?;

        let program = program
            .lines()
            .map(|line| {
                let instruction = line
                    .split_whitespace()
                    .map(str::parse)
                    .collect::<Result<Vec<_>, _>>()?;

                vec_to_array_4(instruction)
            })
            .collect::<Result<Vec<_>>>()?;

        Ok((op_tests, program))
    }

    /// Converts a Vec of len 4 into an array.
    fn vec_to_array_4(v: Vec<usize>) -> Result<[usize; 4]> {
        if v.len() != 4 {
            return Err(anyhow!("Invalid vec len: {}", v.len()));
        }

        let mut a = [0; 4];
        a.copy_from_slice(&v);

        Ok(a)
    }

    /// Creates an mapping from opcode to the function in ops.
    fn deduce_opcodes(
        op_tests: &[OpTest],
        ops: &[fn(&Instruction, &mut Registers); OPS_SIZE],
    ) -> [fn(&Instruction, &mut Registers); OPS_SIZE] {
        // Find [ops_index => opcode].
        let mut confirmed_opcodes = [None; OPS_SIZE];
        while confirmed_opcodes.iter().any(Option::is_none) {
            let mut possible_opcodes: [HashSet<usize>; OPS_SIZE] = Default::default();

            for op_test in op_tests {
                if confirmed_opcodes.contains(&Some(op_test.instruction[0])) {
                    continue;
                }

                ops.iter().enumerate().for_each(|(index, op)| {
                    if confirmed_opcodes[index].is_some() {
                        return;
                    }

                    let mut test = op_test.before;

                    op(&op_test.instruction, &mut test);

                    if test == op_test.after {
                        possible_opcodes[index].insert(op_test.instruction[0]);
                    }
                });
            }

            possible_opcodes
                .into_iter()
                .enumerate()
                .for_each(|(index, possible_opcodes)| {
                    if possible_opcodes.len() == 1
                        && let Some(confirmed_opcode) = possible_opcodes.into_iter().next()
                    {
                        confirmed_opcodes[index] = Some(confirmed_opcode);
                    }
                });
        }

        // Create [opcode => op].
        let mut opcodes_to_ops = confirmed_opcodes
            .into_iter()
            .enumerate()
            .map(|(index, opcode)| (opcode, ops[index]))
            .collect::<Vec<_>>();
        opcodes_to_ops.sort_by_key(|t| t.0);

        array::from_fn(|index| opcodes_to_ops[index].1)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"Before: [3, 2, 1, 1]
9 2 1 2
After:  [3, 2, 2, 1]";

            assert_eq!(part_1(input).unwrap(), 1);
        }
    }
}
