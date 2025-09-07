use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::HashMap;

    use anyhow::{Context, Result, bail};

    pub(super) fn part_1(input: &str) -> Result<Signal> {
        let wires = input
            .lines()
            .map(Wire::try_from)
            .collect::<Result<Vec<_>>>()?;

        let signals = Signals::new();
        let signals = resolve_signals(&wires, signals)?;

        signals
            .get("a")
            .copied()
            .context("Cannot resolve signal for wire a")
    }

    pub(super) fn part_2(input: &str) -> Result<Signal> {
        let a = part_1(input)?;

        let wires = input
            .lines()
            .map(Wire::try_from)
            .collect::<Result<Vec<_>>>()?;

        let signals = Signals::from([("b", a)]);
        let signals = resolve_signals(&wires, signals)?;

        signals
            .get("a")
            .copied()
            .context("Cannot resolve revised signal for wire a")
    }

    /// The ID of a wire.
    type Id<'a> = &'a str;

    /// A 16-bit signal.
    type Signal = u16;

    /// A collection of wire IDs to known signal values.
    type Signals<'a> = HashMap<Id<'a>, Signal>;

    /// Resolves all wire signal values.
    ///
    /// Use init to initialise specific wires to signal values.
    fn resolve_signals<'a>(wires: &'a [Wire<'a>], mut init: Signals<'a>) -> Result<Signals<'a>> {
        while init.len() != wires.len() {
            for wire in wires {
                if init.contains_key(wire.id) {
                    continue;
                }

                if let Some(signal) = wire.op.resolve_signal(&init) {
                    init.entry(wire.id).or_insert(signal);
                }
            }
        }

        Ok(init)
    }

    #[derive(Eq, Hash, PartialEq)]
    enum Operand<'a> {
        Constant(Signal),
        Wire(Id<'a>),
    }

    impl<'a> From<&'a str> for Operand<'a> {
        fn from(value: &'a str) -> Self {
            match value.parse::<Signal>() {
                Ok(signal) => Self::Constant(signal),
                Err(_) => Self::Wire(value),
            }
        }
    }

    impl<'a> Operand<'a> {
        fn resolve_signal(&self, signals: &Signals) -> Option<Signal> {
            match self {
                Operand::Constant(signal) => Some(*signal),
                Operand::Wire(id) => signals.get(id).copied(),
            }
        }
    }

    #[derive(Eq, Hash, PartialEq)]
    enum Op<'a> {
        Assign(Operand<'a>),
        And(Operand<'a>, Operand<'a>),
        Or(Operand<'a>, Operand<'a>),
        Not(Operand<'a>),
        LShift(Operand<'a>, Operand<'a>),
        RShift(Operand<'a>, Operand<'a>),
    }

    impl<'a> TryFrom<&'a str> for Op<'a> {
        type Error = anyhow::Error;

        fn try_from(value: &'a str) -> std::result::Result<Self, Self::Error> {
            if value.contains(" AND ") {
                let Some((operand, other)) = value.split_once(" AND ") else {
                    bail!("Cannot split input into operands: {}", value);
                };

                return Ok(Self::And(operand.into(), other.into()));
            }

            if value.contains(" OR ") {
                let Some((operand, other)) = value.split_once(" OR ") else {
                    bail!("Cannot split input into operands: {}", value);
                };

                return Ok(Self::Or(operand.into(), other.into()));
            }

            if value.starts_with("NOT ") {
                let Some(operand) = value.strip_prefix("NOT ") else {
                    bail!("Cannot extract operand from input: {}", value);
                };

                return Ok(Self::Not(operand.into()));
            }

            if value.contains(" LSHIFT ") {
                let Some((operand, other)) = value.split_once(" LSHIFT ") else {
                    bail!("Cannot split input into operands: {}", value);
                };

                return Ok(Self::LShift(operand.into(), other.into()));
            }

            if value.contains(" RSHIFT ") {
                let Some((operand, other)) = value.split_once(" RSHIFT ") else {
                    bail!("Cannot split input into operands: {}", value);
                };

                return Ok(Self::RShift(operand.into(), other.into()));
            }

            Ok(Self::Assign(value.into()))
        }
    }

    impl<'a> Op<'a> {
        fn resolve_signal(&self, signals: &Signals) -> Option<Signal> {
            match self {
                Op::Assign(operand) => operand.resolve_signal(signals),
                Op::And(operand, other) => {
                    let operand = operand.resolve_signal(signals)?;
                    let other = other.resolve_signal(signals)?;

                    Some(operand & other)
                }
                Op::Or(operand, other) => {
                    let operand = operand.resolve_signal(signals)?;
                    let other = other.resolve_signal(signals)?;

                    Some(operand | other)
                }
                Op::Not(operand) => operand.resolve_signal(signals).map(|signal| !signal),
                Op::LShift(operand, other) => {
                    let operand = operand.resolve_signal(signals)?;
                    let other = other.resolve_signal(signals)?;

                    Some(operand << other)
                }
                Op::RShift(operand, other) => {
                    let operand = operand.resolve_signal(signals)?;
                    let other = other.resolve_signal(signals)?;

                    Some(operand >> other)
                }
            }
        }
    }

    #[derive(Eq, Hash, PartialEq)]
    struct Wire<'a> {
        id: &'a str,
        op: Op<'a>,
    }

    impl<'a> TryFrom<&'a str> for Wire<'a> {
        type Error = anyhow::Error;

        fn try_from(s: &'a str) -> std::result::Result<Self, Self::Error> {
            let Some((op, id)) = s.split_once(" -> ") else {
                bail!("Cannot split input into op and ID");
            };

            let op = op.try_into()?;

            Ok(Self { id, op })
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"123 -> x
456 -> y
x AND y -> d
x OR y -> e
x LSHIFT 2 -> f
y RSHIFT 2 -> g
NOT x -> h
NOT y -> i";

            let wires = input
                .lines()
                .map(Wire::try_from)
                .collect::<Result<Vec<_>>>()
                .unwrap();

            let signals = Signals::new();
            let signals = resolve_signals(&wires, signals).unwrap();

            assert_eq!(signals["d"], 72);
            assert_eq!(signals["e"], 507);
            assert_eq!(signals["f"], 492);
            assert_eq!(signals["g"], 114);
            assert_eq!(signals["h"], 65412);
            assert_eq!(signals["i"], 65079);
            assert_eq!(signals["x"], 123);
            assert_eq!(signals["y"], 456);
        }
    }
}
