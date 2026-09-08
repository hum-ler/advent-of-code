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

    use anyhow::{Context, Result, bail};

    pub(super) fn part_1(input: &str) -> Result<u64> {
        let mut wires = parse_input_into_wires(input)?;

        let ids = find_z_wires(&wires)?;

        while !ids
            .iter()
            .all(|id| wires.get(id).and_then(|wire| wire.output).is_some())
        {
            resolve_wires(&mut wires);
        }

        num_from_z_wires(&ids, &wires).context("Cannot combine z wire outputs")
    }

    pub(super) fn part_2(input: &str) -> Result<String> {
        // See https://en.wikipedia.org/wiki/Adder_(electronics)#Full_adder.
        //
        // For each bit i:
        // a. x_i XOR y_i -> temp_1_i
        // b. x_i AND y_i -> temp_2_i
        // c. temp_1_i XOR c_in_i -> z_i
        // d. temp_1_i AND c_in_i -> i_3_i
        // e. temp_2_i OR temp_3_i -> c_out_i = c_in_i_+_1
        //
        // At bit 0 (since c_in_0 = 0, we have a half adder):
        // a. "x00" XOR "y00" -> "z00"
        // b. "x00" AND "y00" -> c_out_0 = c_in_1
        //
        // At bit 44:
        //  i. for unsigned numbers, c_out_44 is the carryover bit, so c_out_44 = "z45";
        // ii. for signed numbers (2's complement), c_out_44 is the overflow bit.
        //
        // There are exactly 2 + 44 x 5 = 222 wiring statements in the input.

        let wires = parse_input_into_wires(input)?;

        let faulty_links = find_faulty_links(&wires)?;
        if faulty_links.len() != 8 {
            bail!("Incorrect faulty links count: {}", faulty_links.len());
        }

        let mut faulty_links = faulty_links.into_iter().collect::<Vec<_>>();
        faulty_links.sort_unstable();

        Ok(faulty_links.join(","))
    }

    #[derive(Clone, Copy)]
    enum WireInput<'a> {
        Init,
        And(&'a str, &'a str),
        Or(&'a str, &'a str),
        Xor(&'a str, &'a str),
    }

    #[derive(Clone, Copy)]
    struct Wire<'a> {
        id: &'a str,
        input: WireInput<'a>,
        output: Option<bool>,
    }

    impl Wire<'_> {
        fn resolve(&mut self, wires: &HashMap<&str, Wire>) -> Option<bool> {
            if self.output.is_none() {
                match self.input {
                    WireInput::Init => unreachable!(),
                    WireInput::And(wire_1, wire_2) => {
                        if let Some(wire_1_output) = wires.get(wire_1).and_then(|wire| wire.output)
                            && let Some(wire_2_output) =
                                wires.get(wire_2).and_then(|wire| wire.output)
                        {
                            self.output = Some(wire_1_output && wire_2_output);
                        }
                    }
                    WireInput::Or(wire_1, wire_2) => {
                        if let Some(wire_1_output) = wires.get(wire_1).and_then(|wire| wire.output)
                            && let Some(wire_2_output) =
                                wires.get(wire_2).and_then(|wire| wire.output)
                        {
                            self.output = Some(wire_1_output || wire_2_output);
                        }
                    }
                    WireInput::Xor(wire_1, wire_2) => {
                        if let Some(wire_1_output) = wires.get(wire_1).and_then(|wire| wire.output)
                            && let Some(wire_2_output) =
                                wires.get(wire_2).and_then(|wire| wire.output)
                        {
                            self.output = Some(wire_1_output ^ wire_2_output);
                        }
                    }
                }
            }

            self.output
        }
    }

    fn parse_input_into_wires(input: &str) -> Result<HashMap<&str, Wire<'_>>> {
        let Some((init_values, wire_inputs)) = input.split_once("\n\n") else {
            bail!(
                "Cannot split input into init values and wire inputs: {}",
                input
            );
        };

        let mut wires = HashMap::new();

        for line in init_values.lines() {
            let Some((id, value)) = line.split_once(": ") else {
                bail!("Cannot split input into ID and output: {}", line);
            };

            let value = value.parse::<u8>()?;
            let value = value != 0;

            let input = WireInput::Init;
            let output = Some(value);

            wires.entry(id).or_insert(Wire { id, input, output });
        }

        for line in wire_inputs.lines() {
            let Some((wire_input, id)) = line.split_once(" -> ") else {
                bail!("Cannot split input into wire input and ID: {}", line);
            };

            let input = match wire_input {
                s if s.contains(" AND ") => {
                    let Some((wire_1, wire_2)) = wire_input.split_once(" AND ") else {
                        bail!("Cannot split input into wires 1 and 2: {}", wire_input);
                    };

                    if wire_1 < wire_2 {
                        WireInput::And(wire_1, wire_2)
                    } else {
                        WireInput::And(wire_2, wire_1)
                    }
                }
                s if s.contains(" OR ") => {
                    let Some((wire_1, wire_2)) = wire_input.split_once(" OR ") else {
                        bail!("Cannot split input into wires 1 and 2: {}", wire_input);
                    };

                    if wire_1 < wire_2 {
                        WireInput::Or(wire_1, wire_2)
                    } else {
                        WireInput::Or(wire_2, wire_1)
                    }
                }
                s if s.contains(" XOR ") => {
                    let Some((wire_1, wire_2)) = wire_input.split_once(" XOR ") else {
                        bail!("Cannot split input into wires 1 and 2: {}", wire_input);
                    };

                    if wire_1 < wire_2 {
                        WireInput::Xor(wire_1, wire_2)
                    } else {
                        WireInput::Xor(wire_2, wire_1)
                    }
                }
                _ => bail!("Invalid wire input: {}", wire_input),
            };

            wires.entry(id).or_insert(Wire {
                id,
                input,
                output: None,
            });
        }

        Ok(wires)
    }

    /// Gets all the z-wire IDs in sorted order.
    fn find_z_wires<'a>(wires: &HashMap<&'a str, Wire<'a>>) -> Result<Vec<&'a str>> {
        let mut z_wires = wires
            .keys()
            .filter(|id| id.starts_with('z'))
            .copied()
            .collect::<Vec<_>>();
        if z_wires.is_empty() {
            bail!("Cannot find any z wires");
        }

        z_wires.sort_unstable();

        let first = "z00";
        let Some(last) = z_wires.len().checked_sub(1).map(|d| format!("z{:02}", d)) else {
            bail!("Cannot get ID for last z wire");
        };

        if !z_wires.first().is_some_and(|id| *id == first)
            || !z_wires.last().is_some_and(|id| *id == last)
        {
            bail!("Incomplete set of z wires");
        }

        Ok(z_wires)
    }

    fn resolve_wires(wires: &mut HashMap<&str, Wire>) {
        let snapshot = wires.clone();

        for wire in wires.values_mut() {
            wire.resolve(&snapshot);
        }
    }

    /// Combines the values from the z-wires into a number.
    ///
    /// `ids` is the list of z-wire IDs. See [find_z_wires].
    fn num_from_z_wires(ids: &[&str], wires: &HashMap<&str, Wire>) -> Option<u64> {
        ids.iter().rev().try_fold(0, |acc, id| {
            let output = wires.get(id)?.output?;

            Some((acc << 1) | output as u64)
        })
    }

    /// Identifies the wire IDs that are mixed up.
    fn find_faulty_links<'a>(wires: &HashMap<&'a str, Wire<'a>>) -> Result<HashSet<&'a str>> {
        // We will implicitly trust x- and y-wires, and bit 0.

        // Check bit 0.
        if !wires
            .get(&"z00")
            .is_some_and(|z00| matches!(z00.input, WireInput::Xor("x00", "y00")))
        {
            bail!("Cannot find z00");
        }
        if wires
            .values()
            .find(|wire| matches!(wire.input, WireInput::And("x00", "y00")))
            .is_none()
        {
            bail!("Cannot find c_out_0");
        }

        let mut faulty_links = HashSet::new();

        // x_i XOR y_i -> temp_1_i
        // temp_1_i XOR c_in_i -> z_i
        for wire in wires
            .values()
            .filter(|wire| matches!(wire.input, WireInput::Xor(_, _)))
        {
            match wire.input {
                WireInput::Xor(wire_1, wire_2)
                    if wire_1.starts_with('x') && wire_2.starts_with('y') => {}
                _ if wire.id.starts_with('z') => {}
                _ => {
                    faulty_links.insert(wire.id);
                }
            }
        }

        for index in 1..=44 {
            let x = format!("x{:02}", index);
            let y = format!("y{:02}", index);
            let z = format!("z{:02}", index);

            // x_i XOR y_i -> temp_1_i
            // temp_1_i XOR c_in_i -> z_i
            // temp_1_i AND c_in_i -> temp_3_i
            let Some(temp_1) = wires
                .values()
                .find(|wire| matches!(wire.input, WireInput::Xor(a, b) if a == x && b == y))
                .map(|wire| wire.id)
            else {
                bail!("Cannot find {} XOR {}", x, y);
            };

            let Some(z_wire) = wires.get(z.as_str()) else {
                bail!("Cannot retrieve {}", z);
            };

            if !matches!(z_wire.input, WireInput::Xor(a, b) if a == temp_1 || b == temp_1) {
                // Check if the offender is z_i or temp_1.
                if wires
                    .values()
                    .find(|wire| matches!(wire.input, WireInput::And(a, b) if a == temp_1 || b == temp_1))
                    .is_some()
                {
                    faulty_links.insert(z_wire.id);
                } else {
                    faulty_links.insert(temp_1);
                }
            }

            // x_i AND y_i -> temp_2_i
            // temp_2_i OR temp_3_i -> c_out_i
            let Some(temp_2) = wires
                .values()
                .find(|wire| matches!(wire.input, WireInput::And(a, b) if a == x && b == y))
                .map(|wire| wire.id)
            else {
                bail!("Cannot find {} AND {}", x, y);
            };

            if wires
                .values()
                .find(
                    |wire| matches!(wire.input, WireInput::Or(a, b) if a == temp_2 || b == temp_2),
                )
                .is_none()
            {
                faulty_links.insert(temp_2);
            }
        }

        Ok(faulty_links)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1_a() {
            let input = "x00: 1
x01: 1
x02: 1
y00: 0
y01: 1
y02: 0

x00 AND y00 -> z00
x01 XOR y01 -> z01
x02 OR y02 -> z02";

            assert_eq!(part_1(input).unwrap(), 4);
        }

        #[test]
        fn example_1_b() {
            let input = "x00: 1
x01: 0
x02: 1
x03: 1
x04: 0
y00: 1
y01: 1
y02: 1
y03: 1
y04: 1

ntg XOR fgs -> mjb
y02 OR x01 -> tnw
kwq OR kpj -> z05
x00 OR x03 -> fst
tgd XOR rvg -> z01
vdt OR tnw -> bfw
bfw AND frj -> z10
ffh OR nrd -> bqk
y00 AND y03 -> djm
y03 OR y00 -> psh
bqk OR frj -> z08
tnw OR fst -> frj
gnj AND tgd -> z11
bfw XOR mjb -> z00
x03 OR x00 -> vdt
gnj AND wpb -> z02
x04 AND y00 -> kjc
djm OR pbm -> qhw
nrd AND vdt -> hwm
kjc AND fst -> rvg
y04 OR y02 -> fgs
y01 AND x02 -> pbm
ntg OR kjc -> kwq
psh XOR fgs -> tgd
qhw XOR tgd -> z09
pbm OR djm -> kpj
x03 XOR y03 -> ffh
x00 XOR y04 -> ntg
bfw OR bqk -> z06
nrd XOR fgs -> wpb
frj XOR qhw -> z04
bqk OR frj -> z07
y03 OR x01 -> nrd
hwm AND bqk -> z03
tgd XOR rvg -> z12
tnw OR pbm -> gnj";

            assert_eq!(part_1(input).unwrap(), 2024);
        }
    }
}
