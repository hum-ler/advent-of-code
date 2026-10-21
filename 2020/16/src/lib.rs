use std::fmt::Display;

use anyhow::Result;

mod mapper;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{collections::HashSet, range::RangeInclusive};

    use anyhow::{Context, Result, bail};

    use crate::mapper::Mapper;

    pub(super) fn part_1(input: &str) -> Result<u64> {
        let (fields, _, tickets) = parse_input_into_fields_and_tickets(input)?;

        Ok(tickets
            .iter()
            .map(|ticket| {
                ticket
                    .iter()
                    .filter(|&value| fields.iter().all(|field| !field.is_valid_value(value)))
                    .sum::<u64>()
            })
            .sum())
    }

    pub(super) fn part_2(input: &str) -> Result<u64> {
        let (fields, own_ticket, tickets) = parse_input_into_fields_and_tickets(input)?;

        let mapping = deduce_mapping(&fields, &tickets)?;

        Ok(mapping
            .into_iter()
            .enumerate()
            .filter_map(|(index, name)| name.starts_with("departure").then_some(own_ticket[index]))
            .product())
    }

    struct Field<'a> {
        name: &'a str,
        range_1: RangeInclusive<u64>,
        range_2: RangeInclusive<u64>,
    }

    impl<'a> TryFrom<&'a str> for Field<'a> {
        type Error = anyhow::Error;

        fn try_from(value: &'a str) -> std::result::Result<Self, Self::Error> {
            let Some((name, ranges)) = value.split_once(": ") else {
                bail!("Cannot split input into name and ranges: {}", value);
            };

            let Some((range_1, range_2)) = ranges.split_once(" or ") else {
                bail!("Cannot split input into range 1 and 2: {}", ranges);
            };

            let Some((start, last)) = range_1.split_once('-') else {
                bail!("Cannot split input into start and last: {}", range_1);
            };

            let start = start.parse()?;
            let last = last.parse()?;
            let range_1 = (start..=last).into();

            let Some((start, last)) = range_2.split_once('-') else {
                bail!("Cannot split input into start and last: {}", range_2);
            };

            let start = start.parse()?;
            let last = last.parse()?;
            let range_2 = (start..=last).into();

            Ok(Self {
                name,
                range_1,
                range_2,
            })
        }
    }

    impl Field<'_> {
        fn is_valid_value(&self, value: &u64) -> bool {
            self.range_1.contains(value) || self.range_2.contains(value)
        }
    }

    type Ticket = Vec<u64>;

    fn parse_input_into_fields_and_tickets(
        input: &'_ str,
    ) -> Result<(Vec<Field<'_>>, Ticket, Vec<Ticket>)> {
        let chunks = input.split_terminator("\n\n").collect::<Vec<_>>();
        if chunks.len() != 3 {
            bail!("Invalid input: {}", input);
        }

        let fields = chunks[0]
            .lines()
            .map(Field::try_from)
            .collect::<Result<Vec<_>>>()?;

        let Some(own_ticket) = chunks[1].lines().nth(1) else {
            bail!("Cannot extract own ticket from input: {}", chunks[1]);
        };

        let own_ticket = own_ticket
            .split_terminator(',')
            .map(str::parse)
            .collect::<Result<Vec<_>, _>>()?;

        let tickets = chunks[2]
            .lines()
            .skip(1)
            .map(|line| {
                line.split_terminator(',')
                    .map(str::parse)
                    .collect::<Result<Vec<_>, _>>()
            })
            .collect::<Result<Vec<_>, _>>()?;

        if own_ticket.len() != fields.len()
            || tickets.iter().any(|ticket| ticket.len() != fields.len())
        {
            bail!("Mismatch between field and ticket lengths");
        }

        Ok((fields, own_ticket, tickets))
    }

    /// Deduces col-field_name mapping from given input.
    fn deduce_mapping<'a>(fields: &[Field<'a>], tickets: &[Ticket]) -> Result<Vec<&'a str>> {
        // Filter out the bad tickets.
        let tickets = tickets
            .iter()
            .filter(|ticket| {
                ticket
                    .iter()
                    .all(|value| fields.iter().any(|field| field.is_valid_value(value)))
            })
            .collect::<Vec<_>>();

        // Create a new mapper and keep running through the tickets until mapper is complete.

        let field_names = fields
            .iter()
            .map(|field| field.name)
            .collect::<HashSet<_>>();
        let mut mapper = Mapper::new(field_names);

        while mapper.get().is_none() {
            for ticket in &tickets {
                for (col, value) in ticket.iter().enumerate() {
                    if mapper.col_is_claimed(col) {
                        continue;
                    }

                    let mut candidates = Vec::new();

                    for field in fields {
                        if mapper.field_is_claimed(field.name)
                            || mapper.field_is_rejected(col, field.name)
                        {
                            continue;
                        }

                        if field.is_valid_value(value) {
                            candidates.push(field.name);
                        } else {
                            mapper.reject(col, field.name)?;
                        }
                    }

                    // Only a single possibility, so claim it.
                    if candidates.len() == 1 {
                        mapper.claim(col, candidates[0])?;
                    }
                }
            }
        }

        mapper.get().context("Cannot retrieve mapping")
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"class: 1-3 or 5-7
row: 6-11 or 33-44
seat: 13-40 or 45-50

your ticket:
7,1,14

nearby tickets:
7,3,47
40,4,50
55,2,20
38,6,12";

            assert_eq!(part_1(input).unwrap(), 71);
        }

        #[test]
        fn example_2() {
            let input = r"class: 0-1 or 4-19
row: 0-5 or 8-19
seat: 0-13 or 16-19

your ticket:
11,12,13

nearby tickets:
3,9,18
15,1,5
5,14,9";

            let (fields, _, tickets) = parse_input_into_fields_and_tickets(input).unwrap();

            let mapping = deduce_mapping(&fields, &tickets).unwrap();

            assert_eq!(mapping[0], "row");
            assert_eq!(mapping[1], "class");
            assert_eq!(mapping[2], "seat");
        }
    }
}
