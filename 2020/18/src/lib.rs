use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::cmp::Ordering;

    use anyhow::{Context, Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<u64> {
        let symbols = parse_input_into_symbols(input)?;

        symbols
            .into_iter()
            .map(|row| evaluate_left_to_right(&row))
            .sum()
    }

    pub(super) fn part_2(input: &str) -> Result<u64> {
        let symbols = parse_input_into_symbols(input)?;

        symbols.into_iter().map(|row| evaluate(&row)).sum()
    }

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Symbol {
        Digit(u64),
        Add,
        Multiply,
        LeftBracket,
        RightBracket,
    }

    impl PartialOrd for Symbol {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            // Order by high precedence > low precedence.
            match (self, other) {
                (Self::Add, Self::Add) | (Self::Multiply, Self::Multiply) => Some(Ordering::Equal),
                (Self::Add, Self::Multiply) => Some(Ordering::Greater),
                (Self::Multiply, Self::Add) => Some(Ordering::Less),
                _ => None,
            }
        }
    }

    impl TryFrom<char> for Symbol {
        type Error = anyhow::Error;

        fn try_from(value: char) -> std::result::Result<Self, Self::Error> {
            match value {
                '1' => Ok(Self::Digit(1)),
                '2' => Ok(Self::Digit(2)),
                '3' => Ok(Self::Digit(3)),
                '4' => Ok(Self::Digit(4)),
                '5' => Ok(Self::Digit(5)),
                '6' => Ok(Self::Digit(6)),
                '7' => Ok(Self::Digit(7)),
                '8' => Ok(Self::Digit(8)),
                '9' => Ok(Self::Digit(9)),
                '+' => Ok(Self::Add),
                '*' => Ok(Self::Multiply),
                '(' => Ok(Self::LeftBracket),
                ')' => Ok(Self::RightBracket),
                _ => Err(anyhow!("Invalid symbol: {}", value)),
            }
        }
    }

    fn parse_input_into_symbols(input: &str) -> Result<Vec<Vec<Symbol>>> {
        input
            .lines()
            .map(|line| {
                line.chars()
                    .filter(|ch| !ch.is_whitespace())
                    .map(Symbol::try_from)
                    .collect::<Result<Vec<_>>>()
            })
            .collect()
    }

    fn evaluate_left_to_right(symbols: &[Symbol]) -> Result<u64> {
        // See https://en.wikipedia.org/wiki/Shunting_yard_algorithm.

        let solve = |ops: &mut Vec<Symbol>, values: &mut Vec<u64>| -> Result<()> {
            let op = ops.pop().context("Cannot pop op")?;
            let arg_1 = values.pop().context("Cannot pop arg 1")?;
            let arg_2 = values.pop().context("Cannot pop arg 2")?;

            match op {
                Symbol::Add => values.push(arg_1 + arg_2),
                Symbol::Multiply => values.push(arg_1 * arg_2),
                _ => bail!("Invalid op: {:?}", op),
            }

            Ok(())
        };

        let mut values = Vec::new();
        let mut ops = Vec::new();

        for symbol in symbols {
            match symbol {
                Symbol::Digit(d) => values.push(*d),
                Symbol::Add | Symbol::Multiply => {
                    // Always pull from siding because we want to resolve calculations immediately.
                    if matches!(ops.last(), Some(Symbol::Add) | Some(Symbol::Multiply)) {
                        solve(&mut ops, &mut values)?;
                    }

                    ops.push(*symbol);
                }
                Symbol::LeftBracket => ops.push(Symbol::LeftBracket),
                Symbol::RightBracket => {
                    // Clear all ops until the prev left bracket.
                    while !matches!(ops.last(), Some(Symbol::LeftBracket)) {
                        solve(&mut ops, &mut values)?;
                    }

                    ops.pop().context("Cannot pop left bracket")?;
                }
            }
        }

        // Clear all remaining ops.
        while !ops.is_empty() {
            solve(&mut ops, &mut values)?;
        }

        values.last().copied().context("Cannot get value")
    }

    fn evaluate(symbols: &[Symbol]) -> Result<u64> {
        // See https://en.wikipedia.org/wiki/Shunting_yard_algorithm.

        let solve = |ops: &mut Vec<Symbol>, values: &mut Vec<u64>| -> Result<()> {
            let op = ops.pop().context("Cannot pop op")?;
            let arg_1 = values.pop().context("Cannot pop arg 1")?;
            let arg_2 = values.pop().context("Cannot pop arg 2")?;

            match op {
                Symbol::Add => values.push(arg_1 + arg_2),
                Symbol::Multiply => values.push(arg_1 * arg_2),
                _ => bail!("Invalid op: {:?}", op),
            }

            Ok(())
        };

        let mut values = Vec::new();
        let mut ops = Vec::new();

        for symbol in symbols {
            match symbol {
                Symbol::Digit(d) => values.push(*d),
                Symbol::Add | Symbol::Multiply => {
                    // Pull from siding if precedence is greater or equal.
                    if ops.last().is_some_and(|prev_symbol| prev_symbol >= symbol) {
                        solve(&mut ops, &mut values)?;
                    }

                    ops.push(*symbol);
                }
                Symbol::LeftBracket => ops.push(Symbol::LeftBracket),
                Symbol::RightBracket => {
                    // Clear all ops until the prev left bracket.
                    while !matches!(ops.last(), Some(Symbol::LeftBracket)) {
                        solve(&mut ops, &mut values)?;
                    }

                    ops.pop().context("Cannot pop left bracket")?;
                }
            }
        }

        // Clear all remaining ops.
        while !ops.is_empty() {
            solve(&mut ops, &mut values)?;
        }

        values.last().copied().context("Cannot get value")
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("1 + 2 * 3 + 4 * 5 + 6").unwrap(), 71);
            assert_eq!(part_1("1 + (2 * 3) + (4 * (5 + 6))").unwrap(), 51);
            assert_eq!(part_1("2 * 3 + (4 * 5)").unwrap(), 26);
            assert_eq!(part_1("5 + (8 * 3 + 9 + 3 * 4 * 3)").unwrap(), 437);
            assert_eq!(
                part_1("5 * 9 * (7 * 3 * 3 + 9 * 3 + (8 + 6 * 4))").unwrap(),
                12240
            );
            assert_eq!(
                part_1("((2 + 4 * 9) * (6 + 9 * 8 + 6) + 6) + 2 + 4 * 2").unwrap(),
                13632
            );
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2("1 + 2 * 3 + 4 * 5 + 6").unwrap(), 231);
            assert_eq!(part_2("1 + (2 * 3) + (4 * (5 + 6))").unwrap(), 51);
            assert_eq!(part_2("2 * 3 + (4 * 5)").unwrap(), 46);
            assert_eq!(part_2("5 + (8 * 3 + 9 + 3 * 4 * 3)").unwrap(), 1445);
            assert_eq!(
                part_2("5 * 9 * (7 * 3 * 3 + 9 * 3 + (8 + 6 * 4))").unwrap(),
                669060
            );
            assert_eq!(
                part_2("((2 + 4 * 9) * (6 + 9 * 8 + 6) + 6) + 2 + 4 * 2").unwrap(),
                23340
            );
        }
    }
}
