use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod component_bit_field;

mod solution {
    use std::{collections::HashMap, hash::Hash};

    use anyhow::{Result, anyhow};
    use itertools::Itertools;
    use pathfinding::prelude::bfs;

    use crate::component_bit_field;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let (start, end) = parse_input_into_start_end_areas(input)?;

        bfs(&start, successors, |node| *node == end)
            .map(|path| path.len() - 1) // path includes start
            .ok_or(anyhow!("Cannot find fewest steps"))
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let elements = parse_input_into_elements(input)?;
        if elements.len() > 6 {
            return Err(anyhow!(
                "Too many elements for bit field: {}",
                elements.len()
            ));
        }

        let elerium = 1 << elements.len();
        let elerium_microchip = component_bit_field::element_to_microchip(elerium);
        let elerium_generator = component_bit_field::element_to_generator(elerium);

        let dilithium = 1 << (elements.len() + 1);
        let dilithium_microchip = component_bit_field::element_to_microchip(dilithium);
        let dilithium_generator = component_bit_field::element_to_generator(dilithium);

        let extra_components =
            elerium_microchip | elerium_generator | dilithium_microchip | dilithium_generator;

        let (mut start, mut end) = parse_input_into_start_end_areas(input)?;
        start.floors[0] |= extra_components;
        end.floors[3] |= extra_components;

        bfs(&start, successors, |node| *node == end)
            .map(|path| path.len() - 1) // path includes start
            .ok_or(anyhow!("Cannot find fewest steps"))
    }

    #[derive(Clone, Copy, Default, Eq, Hash, PartialEq)]
    struct ContainmentArea {
        elevator_pos: usize,
        floors: [u16; 4],
    }

    impl ContainmentArea {
        fn new(s: &str, elements: &HashMap<&str, u16>) -> Result<Self> {
            let mut containment_area = ContainmentArea::default();

            for line in s.lines() {
                if line.ends_with(" floor contains nothing relevant.") {
                    continue;
                }

                if line.starts_with("The first floor contains ") {
                    let Some(components) = line
                        .strip_prefix("The first floor contains ")
                        .and_then(|s| s.strip_suffix('.'))
                    else {
                        return Err(anyhow!("Cannot extract components from input: {}", line));
                    };

                    let components = components
                        .split_terminator(", and ")
                        .flat_map(|token| token.split_terminator(" and "))
                        .flat_map(|token| token.split_terminator(", "))
                        .collect::<Vec<_>>();

                    containment_area.floors[0] =
                        component_bit_field::components(&components, elements)?;
                } else if line.starts_with("The second floor contains ") {
                    let Some(components) = line
                        .strip_prefix("The second floor contains ")
                        .and_then(|s| s.strip_suffix('.'))
                    else {
                        return Err(anyhow!("Cannot extract moveables from input: {}", line));
                    };

                    let components = components
                        .split_terminator(", and ")
                        .flat_map(|token| token.split_terminator(" and "))
                        .flat_map(|token| token.split_terminator(", "))
                        .collect::<Vec<_>>();

                    containment_area.floors[1] =
                        component_bit_field::components(&components, elements)?;
                } else if line.starts_with("The third floor contains ") {
                    let Some(components) = line
                        .strip_prefix("The third floor contains ")
                        .and_then(|s| s.strip_suffix('.'))
                    else {
                        return Err(anyhow!("Cannot extract moveables from input: {}", line));
                    };

                    let components = components
                        .split_terminator(", and ")
                        .flat_map(|token| token.split_terminator(" and "))
                        .flat_map(|token| token.split_terminator(", "))
                        .collect::<Vec<_>>();

                    containment_area.floors[2] =
                        component_bit_field::components(&components, elements)?;
                } else {
                    return Err(anyhow!("Invalid input: {}", line));
                }
            }

            Ok(containment_area)
        }

        /// Checks whether the [ContainmentArea] is safe i.e. no microchip will be destroyed by some
        /// generator.
        fn is_safe(&self) -> bool {
            for floor in self.floors {
                // We are safe if all microchips or all generators.
                let microchips = component_bit_field::microchips(floor);
                let generators = component_bit_field::generators(floor);
                if microchips == 0 || generators == 0 {
                    continue;
                }

                // This is a mix, so there is at least 1 generator. Any microchip that is not
                // protected will be destroyed.
                for microchip in component_bit_field::split_components(microchips) {
                    let generator = component_bit_field::microchip_to_generator(microchip);
                    if floor & generator != generator {
                        return false;
                    }
                }
            }

            true
        }
    }

    fn parse_input_into_elements(input: &str) -> Result<HashMap<&str, u16>> {
        let elements = input
            .lines()
            .map(|line| {
                let Some((_, components)) = line
                    .strip_suffix('.')
                    .and_then(|s| s.split_once(" contains "))
                else {
                    return Err(anyhow!("Cannot extract components from input: {}", line));
                };

                Ok(components
                    .split_terminator(", and ")
                    .flat_map(|token| token.split_terminator(" and "))
                    .flat_map(|token| token.split_terminator(", "))
                    .filter_map(|token| {
                        if token.ends_with("-compatible microchip") {
                            token
                                .strip_prefix("a ")
                                .and_then(|s| s.strip_suffix("-compatible microchip"))
                        } else {
                            None
                        }
                    }))
            })
            .flatten_ok()
            .collect::<Result<Vec<_>>>()?;

        component_bit_field::elements(&elements)
    }

    /// Creates the starting [ContainmentArea] from the input, and deduces the corresponding desired
    /// end state.
    fn parse_input_into_start_end_areas(input: &str) -> Result<(ContainmentArea, ContainmentArea)> {
        let elements = parse_input_into_elements(input)?;

        let start = ContainmentArea::new(input, &elements)?;
        let mut end = ContainmentArea {
            elevator_pos: 3,
            ..Default::default()
        };
        end.floors[3] = start.floors.iter().sum();

        Ok((start, end))
    }

    fn successors(node: &ContainmentArea) -> Vec<ContainmentArea> {
        elevator_going_up(node)
            .into_iter()
            .chain(elevator_going_down(node))
            .collect()
    }

    /// Lists the possible states if we ride the elevator up by 1 floor.
    fn elevator_going_up(area: &ContainmentArea) -> Vec<ContainmentArea> {
        if area.elevator_pos == 3 {
            return Vec::new();
        }

        let mut combos = Vec::new();
        for combo in component_bit_field::combos(area.floors[area.elevator_pos]) {
            let mut area = *area;

            area.floors[area.elevator_pos] &= !combo;

            area.elevator_pos += 1;
            area.floors[area.elevator_pos] |= combo;

            if area.is_safe() {
                combos.push(area);
            }
        }

        combos
    }

    /// Lists the possible states if we ride the elevator down by 1 floor.
    fn elevator_going_down(area: &ContainmentArea) -> Vec<ContainmentArea> {
        if area.elevator_pos == 0 {
            return Vec::new();
        }

        // Don't go down anymore if the lower floors are already cleared.
        if area.elevator_pos == 1 && area.floors[0] == 0 {
            return Vec::new();
        }
        if area.elevator_pos == 2 && area.floors[0] == 0 && area.floors[1] == 0 {
            return Vec::new();
        }

        let mut combos = Vec::new();
        for combo in component_bit_field::combos(area.floors[area.elevator_pos]) {
            let mut area = *area;

            area.floors[area.elevator_pos] &= !combo;

            area.elevator_pos -= 1;
            area.floors[area.elevator_pos] |= combo;

            if area.is_safe() {
                combos.push(area);
            }
        }

        combos
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"The first floor contains a hydrogen-compatible microchip and a lithium-compatible microchip.
The second floor contains a hydrogen generator.
The third floor contains a lithium generator.
The fourth floor contains nothing relevant.";

            assert_eq!(part_1(input).unwrap(), 11);
        }
    }
}
