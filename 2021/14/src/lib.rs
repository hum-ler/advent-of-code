use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{
        collections::HashMap,
        iter::Sum,
        ops::{Add, Sub},
    };

    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let (polymer, inserts) = parse_input_into_polymer_and_inserts(input)?;

        let tally = process(10, &polymer, &inserts)?;

        tally
            .min_max_diff()
            .ok_or_else(|| anyhow!("Cannot get diff between min and max"))
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let (polymer, inserts) = parse_input_into_polymer_and_inserts(input)?;

        let tally = process(40, &polymer, &inserts)?;

        tally
            .min_max_diff()
            .ok_or_else(|| anyhow!("Cannot get diff between min and max"))
    }

    /// 'A' -> 0, 'B' -> 1, ... , 'Z' -> 25.
    type Element = usize;

    type Polymer = Vec<Element>;

    /// {(first_element, second_element) -> insert_element}
    type Inserts = HashMap<(Element, Element), Element>;

    #[derive(Clone, Copy, Default)]
    struct Tally {
        /// [element -> count]
        counts: [usize; 26],
    }

    impl Add for Tally {
        type Output = Self;

        fn add(mut self, rhs: Self) -> Self::Output {
            self.counts
                .iter_mut()
                .zip(rhs.counts)
                .for_each(|(first_count, second_count)| {
                    *first_count = first_count.saturating_add(second_count)
                });

            self
        }
    }

    impl Sub for Tally {
        type Output = Self;

        fn sub(mut self, rhs: Self) -> Self::Output {
            self.counts
                .iter_mut()
                .zip(rhs.counts)
                .for_each(|(first_count, second_count)| {
                    *first_count = first_count.saturating_sub(second_count)
                });

            self
        }
    }

    impl Sum for Tally {
        fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
            iter.fold(Default::default(), |acc, tally| acc + tally)
        }
    }

    impl TryFrom<Element> for Tally {
        type Error = anyhow::Error;

        fn try_from(value: Element) -> std::result::Result<Self, Self::Error> {
            if !(0..26).contains(&value) {
                bail!("Invalid value (must be 0..26): {}", value);
            }

            let mut tally = Self::default();
            tally.counts[value] = 1;

            Ok(tally)
        }
    }

    impl TryFrom<&[Element]> for Tally {
        type Error = anyhow::Error;

        fn try_from(value: &[Element]) -> std::result::Result<Self, Self::Error> {
            let mut tally = Self::default();

            for element in value {
                if (0..26).contains(element) {
                    tally.counts[*element] += 1;
                } else {
                    bail!("Invalid element in value (must be 0..26): {}", element);
                }
            }

            Ok(tally)
        }
    }

    impl Tally {
        fn min_max_diff(&self) -> Option<usize> {
            let non_zero_counts = self
                .counts
                .iter()
                .filter(|&count| *count > 0)
                .copied()
                .collect::<Vec<_>>();
            let max_count = non_zero_counts.iter().max()?;
            let min_count = non_zero_counts.iter().min()?;

            // max_count >= min_count
            Some(max_count - min_count)
        }
    }

    fn parse_input_into_polymer_and_inserts(input: &str) -> Result<(Polymer, Inserts)> {
        if !input.is_ascii() {
            bail!("Invalid input (not ASCII): {}", input);
        }

        let Some((polymer, inserts)) = input.split_once("\n\n") else {
            bail!("Cannot split input into polymer and inserts: {}", input);
        };

        let polymer = polymer
            .bytes()
            .map(|byte: u8| {
                if byte.is_ascii_uppercase() {
                    Ok((byte - b'A') as usize)
                } else {
                    Err(anyhow!(
                        "Invalid input (byte not uppercase ASCII): {}",
                        byte
                    ))
                }
            })
            .collect::<Result<Vec<_>>>()?;

        let inserts = inserts
            .lines()
            .map(|line| {
                let Some((elements, insert_element)) = line.split_once(" -> ") else {
                    bail!(
                        "Cannot split input into elements and insert element: {}",
                        line
                    );
                };
                if elements.len() != 2 {
                    bail!("Invalid elements: {}", elements);
                }
                if insert_element.len() != 1 {
                    bail!("Invalid insert element: {}", insert_element);
                }

                let Some(first_element) = elements.as_bytes().first().copied() else {
                    bail!("Cannot extract first element from input: {}", elements);
                };
                let first_element = if first_element.is_ascii_uppercase() {
                    (first_element - b'A') as usize
                } else {
                    bail!(
                        "Invalid first element (byte not uppercase ASCII: {}",
                        first_element
                    );
                };

                let Some(second_element) = elements.as_bytes().get(1).copied() else {
                    bail!("Cannot extract second element from input: {}", elements);
                };
                let second_element = if second_element.is_ascii_uppercase() {
                    (second_element - b'A') as usize
                } else {
                    bail!(
                        "Invalid second element (byte not uppercase ASCII: {}",
                        second_element
                    );
                };

                let Some(insert_element) = insert_element.as_bytes().first().copied() else {
                    bail!(
                        "Cannot extract insert element from input: {}",
                        insert_element
                    );
                };
                let insert_element = if insert_element.is_ascii_uppercase() {
                    (insert_element - b'A') as usize
                } else {
                    bail!(
                        "Invalid insert element (byte not uppercase ASCII: {}",
                        insert_element
                    );
                };

                Ok(((first_element, second_element), insert_element))
            })
            .collect::<Result<HashMap<_, _>>>()?;

        Ok((polymer, inserts))
    }

    /// Grows the [Polymer] for a specific num of steps.
    ///
    /// Returns the [Tally] of [Element] counts.
    fn process(steps: usize, polymer: &Polymer, inserts: &Inserts) -> Result<Tally> {
        let mut cache = Default::default();

        Ok(polymer
            .array_windows()
            .map(|[first_element, second_element]| {
                process_helper(steps, *first_element, *second_element, inserts, &mut cache)
            })
            .sum::<Result<Tally>>()?

            // The overlap between each window is double-counted, so we substract one copy.
            - polymer[1..polymer.len().saturating_sub(1)].try_into()?)
    }

    /// Tallies the [Element]s that are grown from the given initial pair of elements.
    ///
    /// Returns the [Tally] of element counts.
    fn process_helper(
        steps: usize,
        first_element: Element,
        second_element: Element,
        inserts: &Inserts,
        cache: &mut HashMap<((Element, Element), usize), Tally>,
    ) -> Result<Tally> {
        if let Some(tally) = cache.get(&((first_element, second_element), steps)) {
            return Ok(*tally);
        }

        if steps == 0 {
            return [first_element, second_element].as_slice().try_into();
        }

        let Some(&insert_element) = inserts.get(&(first_element, second_element)) else {
            bail!(
                "Cannot find insert element between {} and {}",
                first_element,
                second_element
            );
        };

        let tally =
            // first_element -> insert_element
            process_helper(steps - 1, first_element, insert_element, inserts, cache)?

            // insert_element -> second_element
            + process_helper(steps - 1, insert_element, second_element, inserts, cache)?

            // insert_element is double-counted, so we subtract one copy.
            - insert_element.try_into()?;

        Ok(*cache
            .entry(((first_element, second_element), steps))
            .or_insert(tally))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"NNCB

CH -> B
HH -> N
CB -> H
NH -> C
HB -> C
HC -> B
HN -> C
NN -> C
BH -> H
NC -> B
NB -> B
BN -> B
BB -> N
BC -> B
CC -> N
CN -> C";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 1588);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 2188189693529);
        }
    }
}
