use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::{HashMap, HashSet};

    use anyhow::{Result, anyhow, bail};
    use z3::{Optimize, SatResult, ast::Int};

    pub(super) fn part_1(input: &str) -> Result<String> {
        let instructions = parse_input_into_instructions(input)?;

        let locations = resolve_all_locations(&instructions);

        if let Some((x, y)) = locations.get("SHOVEL") {
            Ok(format!("{},{}", x, y))
        } else {
            Err(anyhow!("Cannot resolve SHOVEL"))
        }
    }

    pub(super) fn part_2(input: &str) -> Result<String> {
        // Consider the following case of 2 "betweens":
        // (a) B is between A and C;
        // (b) C is between B and D.
        //
        //   A - B - C - D
        //
        // If only the "ends" A & D are known, instructions (a) and (b) cannot be resolved
        // individually.

        let symbols = parse_input_into_symbols(input)?;

        let vars = symbols
            .into_iter()
            .map(|symbol| (symbol, (Int::fresh_const(symbol), Int::fresh_const(symbol))))
            .collect::<HashMap<_, _>>();

        // Apparently there is an instruction that results in a 0.5 which screws with the solution.
        let optimize = Optimize::new();

        soft_assert_instructions(input.lines(), &vars, &optimize)?;

        if let SatResult::Sat = optimize.check(&[])
            && let Some(model) = optimize.get_model()
            && let Some(x) = model.eval(&vars["X"].0, true).and_then(|d| d.as_i64())
            && let Some(y) = model.eval(&vars["X"].1, true).and_then(|d| d.as_i64())
        {
            Ok(format!("{},{}", x, y))
        } else {
            Err(anyhow!("Cannot resolve vars"))
        }
    }

    type Vector2 = (i64, i64);
    type Location = Vector2;
    type Offset = Vector2;

    enum Instruction<'a> {
        Location(Location),
        Offset(Offset, &'a str),
        Interpolate(&'a str, &'a str),
        Extrapolate(&'a str, &'a str),
    }

    fn parse_input_into_instructions(input: &str) -> Result<HashMap<&str, Vec<Instruction<'_>>>> {
        let mut instructions: HashMap<_, Vec<_>> = Default::default();

        for line in input.lines() {
            let Some((id, instruction)) = line.split_once(" is ") else {
                bail!("Cannot split input into ID and instruction: {}", line);
            };

            if instruction.starts_with("at ") {
                let Some((x, y)) = instruction
                    .strip_prefix("at ")
                    .and_then(|s| s.split_once(','))
                else {
                    bail!("Cannot split input into x and y: {}", instruction);
                };

                let x = x.parse()?;
                let y = y.parse()?;

                instructions
                    .entry(id)
                    .or_default()
                    .push(Instruction::Location((x, y)));
            } else if instruction.contains(" from ") {
                let Some((offset, other)) = instruction.split_once(" from ") else {
                    bail!("Cannot split input into offset and other: {}", instruction);
                };

                let Some((x, y)) = offset.split_once(',') else {
                    bail!("Cannot split input into x and y: {}", offset);
                };

                let x = x.parse()?;
                let y = y.parse()?;

                instructions
                    .entry(id)
                    .or_default()
                    .push(Instruction::Offset((x, y), other));
                instructions
                    .entry(other)
                    .or_default()
                    .push(Instruction::Offset((-x, -y), id));
            } else if instruction.starts_with("between ") {
                let Some((other_1, other_2)) = instruction
                    .strip_prefix("between ")
                    .and_then(|s| s.split_once(" and "))
                else {
                    bail!("Cannot split input into others: {}", instruction);
                };

                instructions
                    .entry(id)
                    .or_default()
                    .push(Instruction::Interpolate(other_1, other_2));
                instructions
                    .entry(other_1)
                    .or_default()
                    .push(Instruction::Extrapolate(other_2, id));
                instructions
                    .entry(other_2)
                    .or_default()
                    .push(Instruction::Extrapolate(other_1, id));
            } else {
                bail!("Invalid instruction: {}", instruction);
            }
        }

        Ok(instructions)
    }

    fn resolve_all_locations<'a>(
        instructions: &HashMap<&'a str, Vec<Instruction<'a>>>,
    ) -> HashMap<&'a str, Location> {
        let mut locations = HashMap::new();

        loop {
            let prev_len = locations.len();

            'id: for (id, instructions) in instructions {
                if locations.contains_key(id) {
                    continue;
                }

                for instruction in instructions {
                    match instruction {
                        Instruction::Location(location) => {
                            locations.entry(*id).or_insert(*location);

                            continue 'id;
                        }
                        Instruction::Offset((offset_x, offset_y), other) => {
                            if let Some(&(other_x, other_y)) = locations.get(other) {
                                locations
                                    .entry(*id)
                                    .or_insert((other_x + offset_x, other_y + offset_y));

                                continue 'id;
                            }
                        }
                        Instruction::Interpolate(other_1, other_2) => {
                            if let Some(&(other_1_x, other_1_y)) = locations.get(other_1)
                                && let Some(&(other_2_x, other_2_y)) = locations.get(other_2)
                            {
                                locations.entry(*id).or_insert((
                                    (other_1_x + other_2_x) / 2,
                                    (other_1_y + other_2_y) / 2,
                                ));

                                continue 'id;
                            }
                        }
                        Instruction::Extrapolate(other_1, other_2) => {
                            if let Some(&(other_1_x, other_1_y)) = locations.get(other_1)
                                && let Some(&(other_2_x, other_2_y)) = locations.get(other_2)
                            {
                                locations.entry(*id).or_insert((
                                    other_2_x + other_2_x - other_1_x,
                                    other_2_y + other_2_y - other_1_y,
                                ));

                                continue 'id;
                            }
                        }
                    }
                }
            }

            if locations.len() == prev_len {
                break;
            }
        }

        locations
    }

    fn parse_input_into_symbols(input: &str) -> Result<HashSet<&str>> {
        Ok(input
            .lines()
            .map(|line| {
                let Some((id, instruction)) = line.split_once(" is ") else {
                    bail!("Cannot split input into ID and instruction: {}", line);
                };

                if instruction.starts_with("at ") {
                    Ok(vec![id])
                } else if instruction.contains(" from ") {
                    let Some((_, other)) = instruction.split_once(" from ") else {
                        bail!("Cannot extract other from input: {}", instruction);
                    };

                    Ok(vec![id, other])
                } else if instruction.starts_with("between ") {
                    let Some((other_1, other_2)) = instruction
                        .strip_prefix("between ")
                        .and_then(|s| s.split_once(" and "))
                    else {
                        bail!("Cannot split input into others: {}", instruction);
                    };

                    Ok(vec![id, other_1, other_2])
                } else {
                    Err(anyhow!("Invalid instruction: {}", instruction))
                }
            })
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .flatten()
            .collect())
    }

    fn soft_assert_instructions<'a>(
        instructions: impl IntoIterator<Item = &'a str>,
        vars: &HashMap<&str, (Int, Int)>,
        optimize: &Optimize,
    ) -> Result<()> {
        for instruction in instructions {
            let Some((id, instruction)) = instruction.split_once(" is ") else {
                bail!(
                    "Cannot split input into ID and instruction: {}",
                    instruction
                );
            };

            if instruction.starts_with("at ") {
                let Some((x, y)) = instruction
                    .strip_prefix("at ")
                    .and_then(|s| s.split_once(','))
                else {
                    bail!("Cannot split input into x and y: {}", instruction);
                };

                let x = x.parse::<i64>()?;
                let y = y.parse::<i64>()?;

                optimize.assert(vars[&id].0.eq(Int::from_i64(x)));
                optimize.assert(vars[&id].1.eq(Int::from_i64(y)));
            } else if instruction.contains(" from ") {
                let Some((offset, other)) = instruction.split_once(" from ") else {
                    bail!("Cannot split input into offset and other: {}", instruction);
                };

                let Some((x, y)) = offset.split_once(',') else {
                    bail!("Cannot split input into x and y: {}", offset);
                };

                let x = x.parse::<i64>()?;
                let y = y.parse::<i64>()?;

                optimize.assert(vars[&id].0.eq(&vars[&other].0 + Int::from_i64(x)));
                optimize.assert(vars[&id].1.eq(&vars[&other].1 + Int::from_i64(y)));
            } else if instruction.starts_with("between ") {
                let Some((other_1, other_2)) = instruction
                    .strip_prefix("between ")
                    .and_then(|s| s.split_once(" and "))
                else {
                    bail!("Cannot split input into others: {}", instruction);
                };

                optimize.assert_soft(
                    &(&vars[&id].0 * 2).eq(&vars[&other_1].0 + &vars[&other_2].0),
                    1,
                    None,
                );
                optimize.assert_soft(
                    &(&vars[&id].1 * 2).eq(&vars[&other_1].1 + &vars[&other_2].1),
                    1,
                    None,
                );
            } else {
                bail!("Invalid instruction: {}", instruction);
            }
        }

        Ok(())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

            assert_eq!(part_1(input).unwrap(), "10185,13797");
        }
    }
}
