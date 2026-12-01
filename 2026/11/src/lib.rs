use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{
        cmp::{max, min},
        collections::HashSet,
        range::RangeInclusive,
        str::FromStr,
    };

    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<i64> {
        let instructions = input
            .lines()
            .map(str::parse::<Instruction>)
            .collect::<Result<Vec<_>>>()?;

        Ok(instructions
            .into_iter()
            .fold(2026, |acc, instruction| instruction.eval(acc)))
    }

    pub(super) fn part_2(input: &str) -> Result<i64> {
        // At every instruction with a condition, there is a chance of doubling the result. In the
        // example, the upper-bound is already 2^7. In the actual input, there are 80+ conditional
        // instructions, making straight-up computation unfeasible without some way to prune the
        // inputs.

        let instructions = input
            .lines()
            .map(str::parse::<Instruction>)
            .collect::<Result<Vec<_>>>()?;

        let ranges =
            instructions
                .into_iter()
                .rev()
                .fold(vec![(2026..=2026).into()], |acc, instruction| {
                    let acc = acc
                        .into_iter()
                        .flat_map(|range| instruction.inverse_range(range))
                        .collect();

                    reduce_ranges(acc)
                });

        Ok(ranges
            .into_iter()
            .map(|range| range.last - range.start + 1)
            .sum())
    }

    #[derive(Clone, Copy)]
    enum Condition {
        GreaterThan(i64),
        LessThan(i64),
    }

    impl FromStr for Condition {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            if s.starts_with("> ") {
                let Some(operand) = s.strip_prefix("> ") else {
                    bail!("Cannot extract operand from input: {}", s);
                };

                let operand = operand.parse()?;

                Ok(Self::GreaterThan(operand))
            } else if s.starts_with("< ") {
                let Some(operand) = s.strip_prefix("< ") else {
                    bail!("Cannot extract operand from input: {}", s);
                };

                let operand = operand.parse()?;

                Ok(Self::LessThan(operand))
            } else {
                Err(anyhow!("Invalid condition: {}", s))
            }
        }
    }

    impl Condition {
        fn eval(&self, acc: i64) -> bool {
            match self {
                Self::GreaterThan(operand) => acc > *operand,
                Self::LessThan(operand) => acc < *operand,
            }
        }
    }

    enum Instruction {
        Add(i64, Option<Condition>),
        Sub(i64, Option<Condition>),
    }

    impl FromStr for Instruction {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let (instruction, condition) = if s.contains(" if acc ") {
                let Some((instruction, condition)) = s.split_once(" if acc ") else {
                    bail!("Cannot split input into instruction and condition: {}", s);
                };

                (instruction, Some(condition))
            } else {
                (s, None)
            };

            let condition = if let Some(condition) = condition {
                Some(condition.parse()?)
            } else {
                None
            };

            if instruction.starts_with("acc = acc + ") {
                let Some(operand) = instruction.strip_prefix("acc = acc + ") else {
                    bail!("Cannot extract operand from input: {}", instruction);
                };

                let operand = operand.parse()?;

                Ok(Self::Add(operand, condition))
            } else if instruction.starts_with("acc = ") && instruction.ends_with(" - acc") {
                let Some(operand) = instruction
                    .strip_prefix("acc = ")
                    .and_then(|s| s.strip_suffix(" - acc"))
                else {
                    bail!("Cannot extract operand from input: {}", instruction);
                };

                let operand = operand.parse()?;

                Ok(Self::Sub(operand, condition))
            } else {
                Err(anyhow!("Invalid instruction: {}", instruction))
            }
        }
    }

    impl Instruction {
        fn eval(&self, acc: i64) -> i64 {
            match self {
                Self::Add(operand, condition) => {
                    if condition.is_none_or(|condition| condition.eval(acc)) {
                        acc + operand
                    } else {
                        acc
                    }
                }
                Self::Sub(operand, condition) => {
                    if condition.is_none_or(|condition| condition.eval(acc)) {
                        operand - acc
                    } else {
                        acc
                    }
                }
            }
        }

        #[allow(unused)]
        fn inverse(&self, output: i64) -> HashSet<i64> {
            let mut inputs = HashSet::new();

            match self {
                Self::Add(operand, condition) => {
                    let input = output - operand;

                    if condition.is_none_or(|condition| condition.eval(input)) {
                        inputs.insert(input);
                    }

                    if condition.is_some_and(|condition| !condition.eval(output)) {
                        inputs.insert(output);
                    }
                }
                Self::Sub(operand, condition) => {
                    let input = operand - output;

                    if condition.is_none_or(|condition| condition.eval(input)) {
                        inputs.insert(input);
                    }

                    if condition.is_some_and(|condition| !condition.eval(output)) {
                        inputs.insert(output);
                    }
                }
            }

            inputs
        }

        fn inverse_range(&self, output: RangeInclusive<i64>) -> Vec<RangeInclusive<i64>> {
            let mut inputs = Vec::new();

            match self {
                Self::Add(operand, None) => {
                    inputs.push(((output.start - operand)..=(output.last - operand)).into());
                }
                Self::Sub(operand, None) => {
                    inputs.push(((operand - output.last)..=(operand - output.start)).into());
                }
                Self::Add(operand, Some(condition)) => {
                    let mut input_start = output.start - operand;
                    let mut input_last = output.last - operand;
                    let mut output_start = output.start;
                    let mut output_last = output.last;

                    match condition {
                        Condition::GreaterThan(boundary) => {
                            input_start = max(input_start, boundary + 1);
                            output_last = min(output_last, *boundary);
                        }
                        Condition::LessThan(boundary) => {
                            input_last = min(input_last, boundary - 1);
                            output_start = max(output_start, *boundary);
                        }
                    }

                    if input_last >= input_start {
                        inputs.push((input_start..=input_last).into());
                    }
                    if output_last >= output_start {
                        inputs.push((output_start..=output_last).into());
                    }
                }
                Self::Sub(operand, Some(condition)) => {
                    let mut input_start = operand - output.last;
                    let mut input_last = operand - output.start;
                    let mut output_start = output.start;
                    let mut output_last = output.last;

                    match condition {
                        Condition::GreaterThan(boundary) => {
                            input_start = max(input_start, boundary + 1);
                            output_last = min(output_last, *boundary);
                        }
                        Condition::LessThan(boundary) => {
                            input_last = min(input_last, boundary - 1);
                            output_start = max(output_start, *boundary);
                        }
                    }

                    if input_last >= input_start {
                        inputs.push((input_start..=input_last).into());
                    }
                    if output_last >= output_start {
                        inputs.push((output_start..=output_last).into());
                    }
                }
            }

            inputs
        }
    }

    fn reduce_ranges(mut ranges: Vec<RangeInclusive<i64>>) -> Vec<RangeInclusive<i64>> {
        if ranges.len() < 2 {
            return ranges;
        }

        ranges.sort_unstable_by_key(|range| range.start);
        ranges.reverse();

        let mut reduced_ranges = vec![ranges.pop().expect("Cannot pop from non-empty Vec")];

        while let Some(range) = ranges.pop()
            && let Some(reduced) = reduced_ranges.last_mut()
        {
            // reduced.start <= range.start.

            if reduced.last + 1 < range.start {
                reduced_ranges.push(range);

                continue;
            }

            if reduced.last < range.last {
                *reduced = (reduced.start..=range.last).into();
            }
        }

        reduced_ranges
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 3545);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 40);
        }
    }
}
