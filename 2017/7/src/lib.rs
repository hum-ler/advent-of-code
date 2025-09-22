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

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<String> {
        let programs = parse_input_into_programs(input)?;

        programs
            .into_values()
            .find_map(|program| {
                program
                    .is_supported_by
                    .is_none()
                    .then(|| String::from(program.name))
            })
            .ok_or(anyhow!(
                "Cannot find program not supported by another program"
            ))
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let programs = parse_input_into_programs(input)?;

        // Find the lightest unbalanced program. Every supporter (also unbalanced) will be heavier.
        let mut cache = HashMap::new();
        let Some(unbalanced_program) = programs
            .keys()
            .filter(|&program| is_balanced(program, &programs, &mut cache) == Some(false))
            .collect::<Vec<_>>() // workaround multiple mutable borrows of cache
            .into_iter()
            .min_by_key(|&program| cumulative_weight(program, &programs, &mut cache))
        else {
            return Err(anyhow!("Cannot find lightest unbalanced program"));
        };

        calculate_correction(unbalanced_program, &programs, &mut cache)
            .ok_or(anyhow!("Cannot determine the correct weight"))
    }

    #[derive(Clone)]
    struct Program<'a> {
        name: &'a str,
        weight: u32,
        supports: Vec<&'a str>,
        is_supported_by: Option<&'a str>,
    }

    impl<'a> TryFrom<&'a str> for Program<'a> {
        type Error = anyhow::Error;

        fn try_from(value: &'a str) -> std::result::Result<Self, Self::Error> {
            let mut name_weight = value;
            let mut supports = "";
            if value.contains(" -> ") {
                let Some((split_name_weight, split_supports)) = value.split_once(" -> ") else {
                    return Err(anyhow!(
                        "Cannot split input into name, weight and supports: {}",
                        value
                    ));
                };

                name_weight = split_name_weight;
                supports = split_supports;
            }

            let Some((name, weight)) = name_weight
                .strip_suffix(')')
                .and_then(|s| s.split_once(" ("))
            else {
                return Err(anyhow!(
                    "Cannot split input into name and weight: {}",
                    value
                ));
            };

            let weight = weight.parse()?;

            let supports = supports.split_terminator(", ").collect::<Vec<_>>();

            Ok(Self {
                name,
                weight,
                supports,
                is_supported_by: None,
            })
        }
    }

    type Programs<'a> = HashMap<&'a str, Program<'a>>;

    fn parse_input_into_programs<'a>(input: &'a str) -> Result<Programs<'a>> {
        let programs = input
            .lines()
            .map(Program::try_from)
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .map(|program| (program.name, program))
            .collect::<HashMap<_, _>>();

        Ok(update_is_supported_by(programs))
    }

    fn update_is_supported_by(mut programs: Programs) -> Programs {
        let values = programs.values().cloned().collect::<Vec<_>>();

        for program in values {
            for supported_program in program.supports {
                programs.entry(supported_program).and_modify(|program| {
                    program.is_supported_by = Some(supported_program);
                });
            }
        }

        programs
    }

    fn cumulative_weight<'a>(
        program: &str,
        programs: &Programs<'a>,
        cache: &mut HashMap<&'a str, u32>,
    ) -> Option<u32> {
        if cache.contains_key(program) {
            return Some(cache[program]);
        }

        let program = programs.get(program)?;

        let supports_weight = program
            .supports
            .iter()
            .map(|supported_program| cumulative_weight(supported_program, programs, cache))
            .sum::<Option<u32>>()?;

        Some(
            *cache
                .entry(program.name)
                .or_insert(program.weight + supports_weight),
        )
    }

    fn is_balanced<'a>(
        program: &str,
        programs: &Programs<'a>,
        cache: &mut HashMap<&'a str, u32>,
    ) -> Option<bool> {
        let program = programs.get(program)?;

        if program.supports.len() < 2 {
            return Some(true);
        }

        let expected_weight = cumulative_weight(program.supports[0], programs, cache)?;
        Some(program.supports.iter().all(|supported_program| {
            cumulative_weight(supported_program, programs, cache) == Some(expected_weight)
        }))
    }

    /// Finds the supported child with unexpected weight, and then calculates and returns the
    /// correct program weight.
    ///
    /// In order to determine the correct weight, the parent program must support > 2 children.
    /// Otherwise, you cannot tell which one is right and which one is wrong.
    fn calculate_correction<'a>(
        program: &'a str,
        programs: &Programs<'a>,
        cache: &mut HashMap<&'a str, u32>,
    ) -> Option<u32> {
        let parent = programs.get(program)?;

        // cumulative_weight => [program_weight]
        let mut weights: HashMap<u32, Vec<u32>> = HashMap::new();

        for child in &parent.supports {
            let program_weight = programs.get(child)?.weight;
            let cumulative_weight = cumulative_weight(child, programs, cache)?;

            weights
                .entry(cumulative_weight)
                .or_default()
                .push(program_weight);
        }
        if weights.len() != 2 {
            return None;
        }

        // Find the correct cumulative weight.
        let expected_weight = weights
            .iter()
            .find(|(_, program_weights)| program_weights.len() > 1)
            .map(|t| t.0)?;

        // Find the incorrect cumulative and program weights.
        let (unexpected_weight, incorrect_program_weight) =
            weights
                .iter()
                .find_map(|(cumulative_weight, program_weights)| {
                    (program_weights.len() == 1).then_some((cumulative_weight, program_weights[0]))
                })?;

        // expected_weight - cumulative_weight_of_children
        Some(expected_weight - (unexpected_weight - incorrect_program_weight))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"pbga (66)
xhth (57)
ebii (61)
havc (66)
ktlj (57)
fwft (72) -> ktlj, cntj, xhth
qoyq (66)
padx (45) -> pbga, havc, qoyq
tknk (41) -> ugml, padx, fwft
jptl (61)
ugml (68) -> gyxo, ebii, jptl
gyxo (61)
cntj (57)";

            assert_eq!(part_1(input).unwrap(), "tknk");
        }

        #[test]
        fn example_2() {
            let input = r"pbga (66)
xhth (57)
ebii (61)
havc (66)
ktlj (57)
fwft (72) -> ktlj, cntj, xhth
qoyq (66)
padx (45) -> pbga, havc, qoyq
tknk (41) -> ugml, padx, fwft
jptl (61)
ugml (68) -> gyxo, ebii, jptl
gyxo (61)
cntj (57)";

            assert_eq!(part_2(input).unwrap(), 60);
        }
    }
}
