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
        collections::{HashMap, HashSet},
        range::RangeInclusive,
    };

    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        // Use simple string matching.

        let analysis = MFCSAM.lines().collect::<HashSet<_>>();
        let sues = input
            .lines()
            .map(SimpleSue::try_from)
            .collect::<Result<Vec<_>>>()?;

        for sue in sues {
            if sue.characteristics.is_subset(&analysis) {
                return Ok(sue.id);
            }
        }

        Err(anyhow!("Cannot find Sue with matching characteristics"))
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let analysis = characteristic_ranges(MFCSAM)?;
        let sues = input
            .lines()
            .map(QuantifiedSue::try_from)
            .collect::<Result<Vec<_>>>()?;

        for sue in sues {
            if sue
                .characteristics
                .iter()
                .all(|(characteristic, quantity)| {
                    analysis
                        .get(characteristic)
                        .is_some_and(|range| range.contains(quantity))
                })
            {
                return Ok(sue.id);
            }
        }

        Err(anyhow!("Cannot find Sue with matching characteristics"))
    }

    /// Output from MFCSAM.
    const MFCSAM: &str = r"children: 3
cats: 7
samoyeds: 2
pomeranians: 3
akitas: 0
vizslas: 0
goldfish: 5
trees: 3
cars: 2
perfumes: 1";

    struct SimpleSue<'a> {
        id: u32,
        characteristics: HashSet<&'a str>,
    }

    impl<'a> TryFrom<&'a str> for SimpleSue<'a> {
        type Error = anyhow::Error;

        fn try_from(value: &'a str) -> std::result::Result<Self, Self::Error> {
            let Some((id, characteristics)) =
                value.strip_prefix("Sue ").and_then(|s| s.split_once(": "))
            else {
                bail!("Cannot split input into ID and characteristics: {}", value);
            };

            let id = id.parse()?;
            let characteristics = characteristics
                .split_terminator(", ")
                .collect::<HashSet<_>>();

            Ok(Self {
                id,
                characteristics,
            })
        }
    }

    struct QuantifiedSue<'a> {
        id: u32,
        characteristics: HashMap<&'a str, u32>,
    }

    impl<'a> TryFrom<&'a str> for QuantifiedSue<'a> {
        type Error = anyhow::Error;

        fn try_from(value: &'a str) -> std::result::Result<Self, Self::Error> {
            let Some((id, characteristics)) =
                value.strip_prefix("Sue ").and_then(|s| s.split_once(": "))
            else {
                bail!("Cannot split input into ID and characteristics: {}", value);
            };

            let id = id.parse()?;

            let characteristics = characteristics
                .split_terminator(", ")
                .map(|token| {
                    let Some((characteristic, quantity)) = token.split_once(": ") else {
                        bail!(
                            "Cannot split input into characteristic and quantity: {}",
                            token
                        );
                    };

                    Ok((characteristic, quantity.parse()?))
                })
                .collect::<Result<HashMap<_, _>>>()?;

            Ok(Self {
                id,
                characteristics,
            })
        }
    }

    /// Parses characteristics for range matching.
    fn characteristic_ranges(mfcsam: &str) -> Result<HashMap<&str, RangeInclusive<u32>>> {
        mfcsam
            .lines()
            .map(|line| {
                let Some((characteristic, quantity)) = line.split_once(": ") else {
                    bail!(
                        "Cannot split input into characteristic and quantity: {}",
                        line
                    );
                };

                let quantity = quantity.parse()?;

                match characteristic {
                    "cats" | "trees" => Ok((characteristic, (quantity + 1..=u32::MAX).into())),
                    "pomeranians" | "goldfish" => {
                        if quantity > 0 {
                            Ok((characteristic, (0..=quantity - 1).into()))
                        } else {
                            Err(anyhow!(
                                "Invalid quantity for characteristic: {}",
                                characteristic
                            ))
                        }
                    }
                    _ => Ok((characteristic, (quantity..=quantity).into())),
                }
            })
            .collect()
    }
}
