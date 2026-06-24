use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{cmp::Reverse, str::FromStr};

    use anyhow::{Result, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let mut monkeys = parse_input_into_monkeys(input)?;

        for _ in 0..20 {
            monkeys = round_with_division_relief(monkeys, 3);
        }

        monkey_business(&monkeys)
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        // Note that in the input and the example, the tests are all prime numbers. Using Chinese
        // Remainder Theorem, we can keep the item small while preserving the test results by taking
        // the modulus of the product of the prime numbers.

        let mut monkeys = parse_input_into_monkeys(input)?;

        let modulus = monkeys.iter().map(|monkey| monkey.test).product();

        for _ in 0..10000 {
            monkeys = round_with_modulus_relief(monkeys, modulus);
        }

        monkey_business(&monkeys)
    }

    struct Monkey {
        items: Vec<u64>,
        operation: Box<dyn Fn(u64) -> u64>,
        test: u64,
        target_if_true: usize,
        target_if_false: usize,
        inspections: usize,
    }

    impl FromStr for Monkey {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let lines = s.lines().collect::<Vec<_>>();
            if lines.len() != 6 {
                bail!("Invalid input: {}", s);
            }

            if !lines[0].starts_with("Monkey ") {
                bail!("Invalid line 0: {}", lines[0]);
            }

            let Some(items) = lines[1].strip_prefix("  Starting items: ") else {
                bail!("Cannot extract items from input: {}", lines[1]);
            };
            let items = items
                .split_terminator(", ")
                .map(str::parse)
                .collect::<Result<Vec<_>, _>>()?;

            let Some(operation) = lines[2].strip_prefix("  Operation: new = old ") else {
                bail!("Cannot extract operation from input: {}", lines[2]);
            };
            let operation: Box<dyn Fn(u64) -> u64> = match operation {
                "* old" => Box::new(|item| item * item),
                s if s.starts_with("+ ") => {
                    let Some(value) = s.strip_prefix("+ ") else {
                        bail!("Cannot extract value from input: {}", s);
                    };

                    let value = value.parse::<u64>()?;

                    Box::new(move |item| item + value)
                }
                s if s.starts_with("* ") => {
                    let Some(value) = s.strip_prefix("* ") else {
                        bail!("Cannot extract value from input: {}", s);
                    };

                    let value = value.parse::<u64>()?;

                    Box::new(move |item| item * value)
                }
                _ => bail!("Unhandled operation: {}", operation),
            };

            let Some(test) = lines[3].strip_prefix("  Test: divisible by ") else {
                bail!("Cannot extract test from input: {}", lines[3]);
            };
            let test = test.parse()?;

            let Some(target_if_true) = lines[4].strip_prefix("    If true: throw to monkey ")
            else {
                bail!("Cannot extract target if true from input: {}", lines[4]);
            };
            let target_if_true = target_if_true.parse()?;

            let Some(target_if_false) = lines[5].strip_prefix("    If false: throw to monkey ")
            else {
                bail!("Cannot extract target if false from input: {}", lines[5]);
            };
            let target_if_false = target_if_false.parse()?;

            Ok(Self {
                items,
                operation,
                test,
                target_if_true,
                target_if_false,
                inspections: 0,
            })
        }
    }

    fn parse_input_into_monkeys(input: &str) -> Result<Vec<Monkey>> {
        input.split_terminator("\n\n").map(str::parse).collect()
    }

    /// Conducts one round of item passing (each [Monkey] gets one turn).
    ///
    /// Worry is relieved by dividing by the given divisor.
    fn round_with_division_relief(mut monkeys: Vec<Monkey>, divisor: u64) -> Vec<Monkey> {
        let len = monkeys.len();

        for index in 0..len {
            for item in monkeys[index].items.clone() {
                let item = (monkeys[index].operation)(item) / divisor;

                let target = if item.is_multiple_of(monkeys[index].test) {
                    monkeys[index].target_if_true
                } else {
                    monkeys[index].target_if_false
                };

                monkeys[target].items.push(item);
            }

            monkeys[index].inspections += monkeys[index].items.len();
            monkeys[index].items.clear();
        }

        monkeys
    }

    /// Conducts one round of item passing (each [Monkey] gets one turn).
    ///
    /// Worry is relieved by taking the remainder from the given modulus.
    fn round_with_modulus_relief(mut monkeys: Vec<Monkey>, modulus: u64) -> Vec<Monkey> {
        let len = monkeys.len();

        for index in 0..len {
            for item in monkeys[index].items.clone() {
                let item = (monkeys[index].operation)(item) % modulus;

                let target = if item.is_multiple_of(monkeys[index].test) {
                    monkeys[index].target_if_true
                } else {
                    monkeys[index].target_if_false
                };

                monkeys[target].items.push(item);
            }

            monkeys[index].inspections += monkeys[index].items.len();
            monkeys[index].items.clear();
        }

        monkeys
    }

    fn monkey_business(monkeys: &[Monkey]) -> Result<usize> {
        if monkeys.len() < 2 {
            bail!("Too few monkeys");
        }

        let mut inspections = monkeys
            .iter()
            .map(|monkey| monkey.inspections)
            .collect::<Vec<_>>();
        inspections.sort_unstable_by_key(|inspection| Reverse(*inspection));

        Ok(inspections.into_iter().take(2).product())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"Monkey 0:
  Starting items: 79, 98
  Operation: new = old * 19
  Test: divisible by 23
    If true: throw to monkey 2
    If false: throw to monkey 3

Monkey 1:
  Starting items: 54, 65, 75, 74
  Operation: new = old + 6
  Test: divisible by 19
    If true: throw to monkey 2
    If false: throw to monkey 0

Monkey 2:
  Starting items: 79, 60, 97
  Operation: new = old * old
  Test: divisible by 13
    If true: throw to monkey 1
    If false: throw to monkey 3

Monkey 3:
  Starting items: 74
  Operation: new = old + 3
  Test: divisible by 17
    If true: throw to monkey 0
    If false: throw to monkey 1";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 10605);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 2713310158);
        }
    }
}
