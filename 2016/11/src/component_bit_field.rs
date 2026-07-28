//! Represents components (microchips and generators) using a bit field.
//!
//! The bit field is implemented as u16, which is enough to represent up to 8 pairs of microchips +
//! generators. The lower 8 bits are used for microchips, and the upper 8 bits for generators.

use std::collections::HashMap;

use anyhow::{Result, anyhow};
use itertools::Itertools;

/// Generates bit IDs for elements.
pub(crate) fn elements<'a>(elements: &[&'a str]) -> Result<HashMap<&'a str, u16>> {
    if elements.len() > 8 {
        return Err(anyhow!(
            "Too many elements for bit field: {}",
            elements.len()
        ));
    }

    elements
        .iter()
        .enumerate()
        .map(|(index, element)| Ok((*element, 1 << index)))
        .collect()
}

/// Creates a bit field based on the string descriptions of components.
pub(crate) fn components(components: &[&str], elements: &HashMap<&str, u16>) -> Result<u16> {
    Ok(components
        .iter()
        .map(|component| {
            if component.ends_with(" generator") {
                let Some(element) = component
                    .strip_prefix("a ")
                    .and_then(|s| s.strip_suffix(" generator"))
                    .and_then(|s| elements.get(s))
                else {
                    return Err(anyhow!("Cannot extract element from input: {}", component));
                };

                Ok(element_to_generator(*element))
            } else if component.ends_with("-compatible microchip") {
                let Some(element) = component
                    .strip_prefix("a ")
                    .and_then(|s| s.strip_suffix("-compatible microchip"))
                    .and_then(|s| elements.get(s))
                else {
                    return Err(anyhow!("Cannot extract element from input: {}", component));
                };

                Ok(element_to_microchip(*element))
            } else {
                Err(anyhow!("Invalid component: {}", component))
            }
        })
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .sum())
}

/// Converts an element to the corresponding microchip.
pub(crate) fn element_to_microchip(element: u16) -> u16 {
    element
}

/// Converts an element to the corresponding generator.
pub(crate) fn element_to_generator(element: u16) -> u16 {
    element << 8
}

/// Converts a microchip to the corresponding generator.
pub(crate) fn microchip_to_generator(microchip: u16) -> u16 {
    microchip << 8
}

/// Converts a generator to the corresponding microchip.
#[allow(dead_code)]
pub(crate) fn generator_to_microchip(generator: u16) -> u16 {
    generator >> 8
}

/// Extracts the microchips from a bit field.
pub(crate) fn microchips(components: u16) -> u16 {
    components & 255
}

/// Extracts the generators from a bit field.
pub(crate) fn generators(components: u16) -> u16 {
    components & 65280
}

/// Splits a bit field into separate components.
pub(crate) fn split_components(components: u16) -> Vec<u16> {
    [
        1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384, 32768,
    ]
    .into_iter()
    .filter(|component| components & *component == *component)
    .collect()
}

/// Enumerates from a bit field, all the possible combos of 1 or 2 components.
///
/// Used for creating the options of being carried in the elevator.
pub(crate) fn combos(components: u16) -> impl Iterator<Item = u16> {
    let components = split_components(components);

    components.clone().into_iter().chain(
        components
            .into_iter()
            .array_combinations()
            .map(|[component_1, component_2]| component_1 | component_2),
    )
}
