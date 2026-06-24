use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::{HashMap, hash_map::Entry};

    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<i64> {
        let mut monkey_nums = parse_input_into_monkey_nums(input)?;

        while !matches!(monkey_nums.get("root"), Some(MonkeyNum::Value(_))) {
            monkey_nums = monkey_nums
                .iter()
                .map(|(&name, &monkey_num)| match monkey_num {
                    MonkeyNum::Add(operand_1, operand_2) => {
                        if let Some(MonkeyNum::Value(operand_1)) = monkey_nums.get(operand_1)
                            && let Some(MonkeyNum::Value(operand_2)) = monkey_nums.get(operand_2)
                        {
                            (name, MonkeyNum::Value(*operand_1 + *operand_2))
                        } else {
                            (name, monkey_num)
                        }
                    }
                    MonkeyNum::Sub(operand_1, operand_2) => {
                        if let Some(MonkeyNum::Value(operand_1)) = monkey_nums.get(operand_1)
                            && let Some(MonkeyNum::Value(operand_2)) = monkey_nums.get(operand_2)
                        {
                            (name, MonkeyNum::Value(*operand_1 - *operand_2))
                        } else {
                            (name, monkey_num)
                        }
                    }
                    MonkeyNum::Mul(operand_1, operand_2) => {
                        if let Some(MonkeyNum::Value(operand_1)) = monkey_nums.get(operand_1)
                            && let Some(MonkeyNum::Value(operand_2)) = monkey_nums.get(operand_2)
                        {
                            (name, MonkeyNum::Value(*operand_1 * *operand_2))
                        } else {
                            (name, monkey_num)
                        }
                    }
                    MonkeyNum::Div(operand_1, operand_2) => {
                        if let Some(MonkeyNum::Value(operand_1)) = monkey_nums.get(operand_1)
                            && let Some(MonkeyNum::Value(operand_2)) = monkey_nums.get(operand_2)
                        {
                            (name, MonkeyNum::Value(*operand_1 / *operand_2))
                        } else {
                            (name, monkey_num)
                        }
                    }
                    _ => (name, monkey_num),
                })
                .collect();
        }

        if let Some(MonkeyNum::Value(value)) = monkey_nums.get("root") {
            Ok(*value)
        } else {
            Err(anyhow!("Cannot retrieve value of root"))
        }
    }

    pub(super) fn part_2(input: &str) -> Result<i64> {
        let mut monkey_nums = parse_input_into_monkey_nums(input)?;

        // Update root and humn.
        if let Entry::Occupied(mut root) = monkey_nums.entry("root") {
            let root = root.get_mut();

            if let MonkeyNum::Add(operand_1, operand_2) = *root {
                *root = MonkeyNum::Eq(operand_1, operand_2);
            } else {
                bail!("root is not an add operation");
            }
        } else {
            bail!("Cannot find root entry");
        }
        if let Entry::Occupied(mut humn) = monkey_nums.entry("humn") {
            let humn = humn.get_mut();

            if let MonkeyNum::Value(_) = *humn {
                *humn = MonkeyNum::Variable;
            } else {
                bail!("humn is not a value");
            }
        } else {
            bail!("Cannot find humn entry");
        }

        // Create a value lookup table.
        let mut values = monkey_nums
            .iter()
            .map(|(&name, &monkey_num)| {
                if let MonkeyNum::Value(value) = monkey_num {
                    (name, Some(value))
                } else {
                    (name, None)
                }
            })
            .collect::<HashMap<&str, Option<i64>>>();

        // Check for missing entries now, so that we can bluntly use [] access.
        if !monkey_nums
            .iter()
            .all(|(name, monkey_num)| match monkey_num {
                MonkeyNum::Value(_) | MonkeyNum::Variable => values.contains_key(name),
                MonkeyNum::Add(operand_1, operand_2)
                | MonkeyNum::Sub(operand_1, operand_2)
                | MonkeyNum::Mul(operand_1, operand_2)
                | MonkeyNum::Div(operand_1, operand_2)
                | MonkeyNum::Eq(operand_1, operand_2) => {
                    values.contains_key(name)
                        && values.contains_key(operand_1)
                        && values.contains_key(operand_2)
                }
            })
        {
            bail!("At least one missing entry detected");
        }

        while values["humn"].is_none() {
            monkey_nums.iter().try_for_each(|(name, monkey_num)| {
                match monkey_num {
                    MonkeyNum::Add(operand_1, operand_2) => {
                        let resultant = values[name];
                        let value_1 = values[operand_1];
                        let value_2 = values[operand_2];

                        match (resultant, value_1, value_2) {
                            (None, Some(value_1), Some(value_2)) => {
                                values.insert(name, Some(value_1 + value_2));
                            }
                            (Some(resultant), None, Some(value_2)) => {
                                values.insert(operand_1, Some(resultant - value_2));
                            }
                            (Some(resultant), Some(value_1), None) => {
                                values.insert(operand_2, Some(resultant - value_1));
                            }
                            _ => {}
                        }
                    }
                    MonkeyNum::Sub(operand_1, operand_2) => {
                        let resultant = values[name];
                        let value_1 = values[operand_1];
                        let value_2 = values[operand_2];

                        match (resultant, value_1, value_2) {
                            (None, Some(value_1), Some(value_2)) => {
                                values.insert(name, Some(value_1 - value_2));
                            }
                            (Some(resultant), None, Some(value_2)) => {
                                values.insert(operand_1, Some(resultant + value_2));
                            }
                            (Some(resultant), Some(value_1), None) => {
                                values.insert(operand_2, Some(value_1 - resultant));
                            }
                            _ => {}
                        }
                    }
                    MonkeyNum::Mul(operand_1, operand_2) => {
                        let resultant = values[name];
                        let value_1 = values[operand_1];
                        let value_2 = values[operand_2];

                        match (resultant, value_1, value_2) {
                            (None, Some(value_1), Some(value_2)) => {
                                values.insert(name, Some(value_1 * value_2));
                            }
                            (Some(resultant), None, Some(value_2)) => {
                                if value_2 == 0 {
                                    bail!(
                                        "Attempted div by 0: {} = {} * {} => {} = ? * 0",
                                        name,
                                        operand_1,
                                        operand_2,
                                        resultant,
                                    );
                                }

                                values.insert(operand_1, Some(resultant / value_2));
                            }
                            (Some(resultant), Some(value_1), None) => {
                                if value_1 == 0 {
                                    bail!(
                                        "Attempted div by 0: {} = {} * {} => {} = 0 * ?",
                                        name,
                                        operand_1,
                                        operand_2,
                                        resultant,
                                    );
                                }

                                values.insert(operand_2, Some(resultant / value_1));
                            }
                            _ => {}
                        }
                    }
                    MonkeyNum::Div(operand_1, operand_2) => {
                        let resultant = values[name];
                        let value_1 = values[operand_1];
                        let value_2 = values[operand_2];

                        match (resultant, value_1, value_2) {
                            (None, Some(value_1), Some(value_2)) => {
                                if value_2 == 0 {
                                    bail!(
                                        "Attempted div by 0: {} = {} / {}, ? = {} / 0",
                                        name,
                                        operand_1,
                                        operand_2,
                                        value_1,
                                    );
                                }

                                values.insert(name, Some(value_1 / value_2));
                            }
                            (Some(resultant), None, Some(value_2)) => {
                                values.insert(operand_1, Some(resultant * value_2));
                            }
                            (Some(resultant), Some(value_1), None) => {
                                if resultant == 0 {
                                    bail!(
                                        "Attempted div by 0: {} = {} / {}, 0 = {} / ?",
                                        name,
                                        operand_1,
                                        operand_2,
                                        value_1,
                                    );
                                }

                                values.insert(operand_2, Some(value_1 / resultant));
                            }
                            _ => {}
                        }
                    }
                    MonkeyNum::Eq(operand_1, operand_2) => {
                        let resultant = values[name];
                        let value_1 = values[operand_1];
                        let value_2 = values[operand_2];

                        match (resultant, value_1, value_2) {
                            (None, Some(value_1), None) => {
                                values.insert(name, Some(value_1));
                                values.insert(operand_2, Some(value_1));
                            }
                            (None, None, Some(value_2)) => {
                                values.insert(name, Some(value_2));
                                values.insert(operand_1, Some(value_2));
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }

                Ok(())
            })?;
        }

        if let Some(Some(value)) = values.get("humn") {
            Ok(*value)
        } else {
            Err(anyhow!("Cannot retrieve humn"))
        }
    }

    #[derive(Clone, Copy)]
    enum MonkeyNum<'a> {
        Value(i64),
        Add(&'a str, &'a str),
        Sub(&'a str, &'a str),
        Mul(&'a str, &'a str),
        Div(&'a str, &'a str),
        Eq(&'a str, &'a str),
        Variable,
    }

    impl<'a> TryFrom<&'a str> for MonkeyNum<'a> {
        type Error = anyhow::Error;

        fn try_from(value: &'a str) -> std::result::Result<Self, Self::Error> {
            match value {
                s if s.contains(" + ") => {
                    let Some((operand_1, operand_2)) = s.split_once(" + ") else {
                        bail!("Cannot split input into operands 1 and 2: {}", s);
                    };

                    Ok(Self::Add(operand_1, operand_2))
                }
                s if s.contains(" - ") => {
                    let Some((operand_1, operand_2)) = s.split_once(" - ") else {
                        bail!("Cannot split input into operands 1 and 2: {}", s);
                    };

                    Ok(Self::Sub(operand_1, operand_2))
                }
                s if s.contains(" * ") => {
                    let Some((operand_1, operand_2)) = s.split_once(" * ") else {
                        bail!("Cannot split input into operands 1 and 2: {}", s);
                    };

                    Ok(Self::Mul(operand_1, operand_2))
                }
                s if s.contains(" / ") => {
                    let Some((operand_1, operand_2)) = s.split_once(" / ") else {
                        bail!("Cannot split input into operands 1 and 2: {}", s);
                    };

                    Ok(Self::Div(operand_1, operand_2))
                }
                _ => {
                    let value = value.parse()?;

                    Ok(Self::Value(value))
                }
            }
        }
    }

    fn parse_input_into_monkey_nums(input: &str) -> Result<HashMap<&str, MonkeyNum<'_>>> {
        input
            .lines()
            .map(|line| {
                let Some((name, monkey_num)) = line.split_once(": ") else {
                    bail!("Cannot split input into name and monkey num: {}", line);
                };

                let monkey_num = MonkeyNum::try_from(monkey_num)?;

                Ok((name, monkey_num))
            })
            .collect()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"root: pppw + sjmn
dbpl: 5
cczh: sllz + lgvd
zczc: 2
ptdq: humn - dvpt
dvpt: 3
lfqf: 4
humn: 5
ljgn: 2
sjmn: drzm * dbpl
sllz: 4
pppw: cczh / lfqf
lgvd: ljgn * ptdq
drzm: hmdt - zczc
hmdt: 32";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 152);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 301);
        }
    }
}
