use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::{HashMap, VecDeque};

    use anyhow::{Context, Result};

    pub(super) fn part_1(input: &str) -> Result<u64> {
        let reactions = parse_input_into_reactions(input)?;

        ore_units(1, &reactions)
    }

    pub(super) fn part_2(input: &str) -> Result<u64> {
        let reactions = parse_input_into_reactions(input)?;

        let ore_units_per_fuel_unit = ore_units(1, &reactions)?;

        // Find an upper and lower bound.
        // lower_max_fuel is always <= 1000000000000.
        // upper_max_fuel is always > 1000000000000.
        let mut lower_max_fuel = 1000000000000 / ore_units_per_fuel_unit;
        let mut upper_max_fuel = lower_max_fuel + 1024;
        loop {
            let ore_units = ore_units(upper_max_fuel, &reactions)?;
            if ore_units > 1000000000000 {
                break;
            } else {
                lower_max_fuel = upper_max_fuel;
                upper_max_fuel += 1024;
            }
        }

        // Do a binary search.
        loop {
            let pivot = (lower_max_fuel + upper_max_fuel) / 2;

            let ore_units = ore_units(pivot, &reactions)?;
            if ore_units > 1000000000000 {
                upper_max_fuel = pivot;
            } else {
                lower_max_fuel = pivot;
            }

            if upper_max_fuel - lower_max_fuel == 1 {
                return Ok(lower_max_fuel);
            }
        }
    }

    /// Calculates the ore requirement for the given units of fuel.
    fn ore_units(fuel_units: u64, reactions: &Reactions) -> Result<u64> {
        let mut ore_units = 0;
        let mut leftovers: HashMap<&str, u64> = HashMap::new();
        let mut conversions = VecDeque::new();
        conversions.push_back(Quantity {
            chemical: "FUEL",
            units: fuel_units,
        });

        while let Some(conversion) = conversions.pop_front() {
            if conversion.chemical == "ORE" {
                ore_units += conversion.units;
                continue;
            }

            // Use up any leftovers.
            let mut required = conversion.units;
            let leftover = leftovers.entry(conversion.chemical).or_default();
            if *leftover >= required {
                *leftover -= required;
                required = 0;
            } else {
                required -= *leftover;
                *leftover = 0;
            }

            if required == 0 {
                continue;
            }

            let reaction = reactions
                .get(conversion.chemical)
                .with_context(|| format!("Chemical not found: {}", conversion.chemical))?;

            // Calculate the multiplier and remainder.
            let (factor, remainder) = if reaction.output.units >= required {
                (1, reaction.output.units - required)
            } else if required.is_multiple_of(reaction.output.units) {
                (required / reaction.output.units, 0)
            } else {
                let factor = required / reaction.output.units + 1;
                let remainder = factor * reaction.output.units - required;
                (factor, remainder)
            };

            *leftover = remainder; // any leftover is exhausted earlier

            // Merge new inputs.
            for input_quantity in &reaction.input {
                if let Some(pos) = conversions
                    .iter()
                    .position(|quantity| quantity.chemical == input_quantity.chemical)
                    && let Some(existing_quantity_to_convert) = conversions.get_mut(pos)
                {
                    // Merge into existing entry in the queue.
                    existing_quantity_to_convert.units += factor * input_quantity.units;
                } else {
                    // No existing entry, add a new one.
                    conversions.push_back(Quantity {
                        chemical: input_quantity.chemical,
                        units: factor * input_quantity.units,
                    });
                }
            }
        }

        Ok(ore_units)
    }

    #[derive(Eq, Hash, PartialEq)]
    struct Quantity<'a> {
        chemical: &'a str,
        units: u64,
    }

    impl<'a> TryFrom<&'a str> for Quantity<'a> {
        type Error = anyhow::Error;

        fn try_from(value: &'a str) -> std::result::Result<Self, Self::Error> {
            let (units, chemical) = value.split_once(' ').with_context(|| {
                format!("Cannot split input into units and chemical: {}", value)
            })?;

            let units = units.parse()?;

            Ok(Self { chemical, units })
        }
    }

    struct Reaction<'a> {
        input: Vec<Quantity<'a>>,
        output: Quantity<'a>,
    }

    /// (chemical => reaction)
    type Reactions<'a> = HashMap<&'a str, Reaction<'a>>;

    fn parse_input_into_reactions(input: &str) -> Result<Reactions<'_>> {
        input
            .lines()
            .map(|line| {
                let (input, output) = line.split_once(" => ").with_context(|| {
                    format!("Cannot split input into input and output: {}", line)
                })?;

                let output = Quantity::try_from(output)?;

                let input = input
                    .split_terminator(", ")
                    .map(Quantity::try_from)
                    .collect::<Result<Vec<_>>>()?;

                Ok((output.chemical, Reaction { input, output }))
            })
            .collect()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1_a() {
            let input = r"10 ORE => 10 A
1 ORE => 1 B
7 A, 1 B => 1 C
7 A, 1 C => 1 D
7 A, 1 D => 1 E
7 A, 1 E => 1 FUEL";

            assert_eq!(part_1(input).unwrap(), 31);
        }

        #[test]
        fn example_1_b() {
            let input = r"9 ORE => 2 A
8 ORE => 3 B
7 ORE => 5 C
3 A, 4 B => 1 AB
5 B, 7 C => 1 BC
4 C, 1 A => 1 CA
2 AB, 3 BC, 4 CA => 1 FUEL";

            assert_eq!(part_1(input).unwrap(), 165);
        }

        #[test]
        fn example_1_c() {
            let input = r"157 ORE => 5 NZVS
165 ORE => 6 DCFZ
44 XJWVT, 5 KHKGT, 1 QDVJ, 29 NZVS, 9 GPVTF, 48 HKGWZ => 1 FUEL
12 HKGWZ, 1 GPVTF, 8 PSHF => 9 QDVJ
179 ORE => 7 PSHF
177 ORE => 5 HKGWZ
7 DCFZ, 7 PSHF => 2 XJWVT
165 ORE => 2 GPVTF
3 DCFZ, 7 NZVS, 5 HKGWZ, 10 PSHF => 8 KHKGT";

            assert_eq!(part_1(input).unwrap(), 13312);
        }

        #[test]
        fn example_1_d() {
            let input = r"2 VPVL, 7 FWMGM, 2 CXFTF, 11 MNCFX => 1 STKFG
17 NVRVD, 3 JNWZP => 8 VPVL
53 STKFG, 6 MNCFX, 46 VJHF, 81 HVMC, 68 CXFTF, 25 GNMV => 1 FUEL
22 VJHF, 37 MNCFX => 5 FWMGM
139 ORE => 4 NVRVD
144 ORE => 7 JNWZP
5 MNCFX, 7 RFSQX, 2 FWMGM, 2 VPVL, 19 CXFTF => 3 HVMC
5 VJHF, 7 MNCFX, 9 VPVL, 37 CXFTF => 6 GNMV
145 ORE => 6 MNCFX
1 NVRVD => 8 CXFTF
1 VJHF, 6 MNCFX => 4 RFSQX
176 ORE => 6 VJHF";

            assert_eq!(part_1(input).unwrap(), 180697);
        }

        #[test]
        fn example_1_e() {
            let input = r"171 ORE => 8 CNZTR
7 ZLQW, 3 BMBT, 9 XCVML, 26 XMNCP, 1 WPTQ, 2 MZWV, 1 RJRHP => 4 PLWSL
114 ORE => 4 BHXH
14 VRPVC => 6 BMBT
6 BHXH, 18 KTJDG, 12 WPTQ, 7 PLWSL, 31 FHTLT, 37 ZDVW => 1 FUEL
6 WPTQ, 2 BMBT, 8 ZLQW, 18 KTJDG, 1 XMNCP, 6 MZWV, 1 RJRHP => 6 FHTLT
15 XDBXC, 2 LTCX, 1 VRPVC => 6 ZLQW
13 WPTQ, 10 LTCX, 3 RJRHP, 14 XMNCP, 2 MZWV, 1 ZLQW => 1 ZDVW
5 BMBT => 4 WPTQ
189 ORE => 9 KTJDG
1 MZWV, 17 XDBXC, 3 XCVML => 2 XMNCP
12 VRPVC, 27 CNZTR => 2 XDBXC
15 KTJDG, 12 BHXH => 5 XCVML
3 BHXH, 2 VRPVC => 7 MZWV
121 ORE => 7 VRPVC
7 XCVML => 6 RJRHP
5 BHXH, 4 VRPVC => 5 LTCX";

            assert_eq!(part_1(input).unwrap(), 2210736);
        }

        #[test]
        fn example_2_a() {
            let input = r"157 ORE => 5 NZVS
165 ORE => 6 DCFZ
44 XJWVT, 5 KHKGT, 1 QDVJ, 29 NZVS, 9 GPVTF, 48 HKGWZ => 1 FUEL
12 HKGWZ, 1 GPVTF, 8 PSHF => 9 QDVJ
179 ORE => 7 PSHF
177 ORE => 5 HKGWZ
7 DCFZ, 7 PSHF => 2 XJWVT
165 ORE => 2 GPVTF
3 DCFZ, 7 NZVS, 5 HKGWZ, 10 PSHF => 8 KHKGT";

            assert_eq!(part_2(input).unwrap(), 82892753);
        }

        #[test]
        fn example_2_b() {
            let input = r"2 VPVL, 7 FWMGM, 2 CXFTF, 11 MNCFX => 1 STKFG
17 NVRVD, 3 JNWZP => 8 VPVL
53 STKFG, 6 MNCFX, 46 VJHF, 81 HVMC, 68 CXFTF, 25 GNMV => 1 FUEL
22 VJHF, 37 MNCFX => 5 FWMGM
139 ORE => 4 NVRVD
144 ORE => 7 JNWZP
5 MNCFX, 7 RFSQX, 2 FWMGM, 2 VPVL, 19 CXFTF => 3 HVMC
5 VJHF, 7 MNCFX, 9 VPVL, 37 CXFTF => 6 GNMV
145 ORE => 6 MNCFX
1 NVRVD => 8 CXFTF
1 VJHF, 6 MNCFX => 4 RFSQX
176 ORE => 6 VJHF";

            assert_eq!(part_2(input).unwrap(), 5586022);
        }

        #[test]
        fn example_2_c() {
            let input = r"171 ORE => 8 CNZTR
7 ZLQW, 3 BMBT, 9 XCVML, 26 XMNCP, 1 WPTQ, 2 MZWV, 1 RJRHP => 4 PLWSL
114 ORE => 4 BHXH
14 VRPVC => 6 BMBT
6 BHXH, 18 KTJDG, 12 WPTQ, 7 PLWSL, 31 FHTLT, 37 ZDVW => 1 FUEL
6 WPTQ, 2 BMBT, 8 ZLQW, 18 KTJDG, 1 XMNCP, 6 MZWV, 1 RJRHP => 6 FHTLT
15 XDBXC, 2 LTCX, 1 VRPVC => 6 ZLQW
13 WPTQ, 10 LTCX, 3 RJRHP, 14 XMNCP, 2 MZWV, 1 ZLQW => 1 ZDVW
5 BMBT => 4 WPTQ
189 ORE => 9 KTJDG
1 MZWV, 17 XDBXC, 3 XCVML => 2 XMNCP
12 VRPVC, 27 CNZTR => 2 XDBXC
15 KTJDG, 12 BHXH => 5 XCVML
3 BHXH, 2 VRPVC => 7 MZWV
121 ORE => 7 VRPVC
7 XCVML => 6 RJRHP
5 BHXH, 4 VRPVC => 5 LTCX";

            assert_eq!(part_2(input).unwrap(), 460664);
        }
    }
}
