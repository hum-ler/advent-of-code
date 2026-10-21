use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{cmp::max, collections::HashMap};

    use anyhow::{Context, Result, bail};
    use itertools::Itertools;

    pub(super) fn part_1(input: &str) -> Result<i32> {
        // See https://en.wikipedia.org/wiki/Held–Karp_algorithm.
        // See https://en.wikipedia.org/wiki/Travelling_salesman_problem.

        let persons = parse_input_into_persons(input);
        let costs = parse_input_into_directional_cost(input, &persons)?;
        let ids = persons.into_values().collect::<Vec<_>>();
        let costs = convert_from_directional_to_undirectional_cost(&ids, &costs)?;

        optimal_seating_with_circuit(&ids, &costs)
    }

    pub(super) fn part_2(input: &str) -> Result<i32> {
        // Part 2 converts the Travelling Salesman Problem from part 1 into a Travelling Salesman
        // Path Problem.
        //
        // By introducing the neutral person, we effectively break the circle and just make everyone
        // sit in a row.

        let persons = parse_input_into_persons(input);
        let costs = parse_input_into_directional_cost(input, &persons)?;
        let ids = persons.into_values().collect::<Vec<_>>();
        let costs = convert_from_directional_to_undirectional_cost(&ids, &costs)?;

        optimal_seating_without_circuit(&ids, &costs)
    }

    /// Bit representing a person.
    type Id = u8;

    /// Bit field of [Id]s already seated.
    ///
    /// 8 bits, so up to 8 [Id]s can be represented.
    type Seated = u8;

    /// Map of person name to [Id].
    ///
    /// name -> id
    type Persons<'a> = HashMap<&'a str, u8>;

    /// Happiness unit change when one person sits next to another.
    ///
    /// May be used for either:
    /// (i) directed change from id_from to id_to;
    /// (ii) undirected net change for the pair (id_from, id_to).
    ///
    /// (id_from, id_to) -> happiness_unit_change
    type Costs = HashMap<(Id, Id), i32>;

    /// (last_id_seated, all_ids_seated) -> happiness_unit_change
    type OptimalSeating = HashMap<(Id, Seated), i32>;

    fn parse_input_into_persons(input: &'_ str) -> Persons<'_> {
        input
            .lines()
            .filter_map(|line| line.split_whitespace().next())
            .unique()
            .enumerate()
            .map(|(index, name)| (name, 1 << index))
            .collect()
    }

    fn parse_input_into_directional_cost(input: &str, persons: &Persons) -> Result<Costs> {
        input
            .lines()
            .map(|line| {
                let Some((from, to)) = line.split_once(" happiness units by sitting next to ")
                else {
                    bail!("Cannot split input into from and to: {}", line);
                };

                let to = to
                    .strip_suffix('.')
                    .and_then(|name| persons.get(name))
                    .with_context(|| format!("Cannot get person: {}", to))?;

                let Some((from, cost)) = from.split_once(" would ") else {
                    bail!("Cannot split input into from and cost: {}", from);
                };

                let from = persons
                    .get(from)
                    .with_context(|| format!("Cannot get person: {}", from))?;

                let cost = match cost.split_once(' ') {
                    Some(("gain", value)) => value.parse()?,
                    Some(("lose", value)) => -value.parse::<i32>()?,
                    _ => bail!("Invalid cost: {}", cost),
                };

                Ok(((*from, *to), cost))
            })
            .collect()
    }

    /// Combines the cost going from one direction (ID to ID) with that of the opposite direction.
    fn convert_from_directional_to_undirectional_cost(
        ids: &[u8],
        directional_costs: &Costs,
    ) -> Result<Costs> {
        ids.iter()
            .array_combinations()
            .map(|[&id_1, &id_2]| {
                let cost_1_to_2 = directional_costs.get(&(id_1, id_2)).with_context(|| {
                    format!("Cannot get directional cost from {} to {}", id_1, id_2)
                })?;
                let cost_2_to_1 = directional_costs.get(&(id_2, id_1)).with_context(|| {
                    format!("Cannot get directional cost from {} to {}", id_2, id_1)
                })?;

                let cost = cost_1_to_2 + cost_2_to_1;

                Ok([((id_1, id_2), cost), ((id_2, id_1), cost)])
            })
            .flatten_ok()
            .collect()
    }

    /// Finds the seating arrangement in a circle with the optimal (positive direction) happiness
    /// unit change.
    fn optimal_seating_with_circuit(ids: &[Id], costs: &Costs) -> Result<i32> {
        // Just pick any ID to start from.
        let start_id = 1;
        let init = OptimalSeating::from([((start_id, start_id), 0)]);

        optimal_seating(init, ids, costs)?
            .into_iter()
            .map(|((last_id_seated, _), cost)| cost + costs[&(last_id_seated, start_id)])
            .max()
            .context("Cannot find max cost")
    }

    fn optimal_seating(init: OptimalSeating, ids: &[Id], costs: &Costs) -> Result<OptimalSeating> {
        let mut optimal_seating = init.clone();

        // Keep extending the path until all persons are seated.
        for _ in 2..=ids.len() {
            optimal_seating = extend_seating(optimal_seating, ids, costs);
        }

        Ok(optimal_seating)
    }

    /// Extends the optimal seating arrangement by adding one more [Person].
    fn extend_seating(
        prev_optimal_seating: OptimalSeating,
        ids: &[Id],
        costs: &Costs,
    ) -> OptimalSeating {
        let mut next_optimal_seating = OptimalSeating::new();

        for ((last_id_seated, all_ids_seated), cost) in prev_optimal_seating {
            for id in ids {
                if all_ids_seated & id == *id {
                    continue;
                }

                let entry = next_optimal_seating
                    .entry((*id, all_ids_seated | id))
                    .or_insert(i32::MIN);
                *entry = max(*entry, cost + costs[&(last_id_seated, *id)]);
            }
        }

        next_optimal_seating
    }

    /// Finds the seating arrangement (in a broken circle) with the optimal (positive direction)
    /// happiness unit change.
    fn optimal_seating_without_circuit(ids: &[Id], costs: &Costs) -> Result<i32> {
        // Can start from any ID.
        let init = ids
            .iter()
            .map(|id| ((*id, *id), 0))
            .collect::<OptimalSeating>();

        optimal_seating(init, ids, costs)?
            .into_values()
            .max()
            .context("Cannot find max cost")
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"Alice would gain 54 happiness units by sitting next to Bob.
Alice would lose 79 happiness units by sitting next to Carol.
Alice would lose 2 happiness units by sitting next to David.
Bob would gain 83 happiness units by sitting next to Alice.
Bob would lose 7 happiness units by sitting next to Carol.
Bob would lose 63 happiness units by sitting next to David.
Carol would lose 62 happiness units by sitting next to Alice.
Carol would gain 60 happiness units by sitting next to Bob.
Carol would gain 55 happiness units by sitting next to David.
David would gain 46 happiness units by sitting next to Alice.
David would lose 7 happiness units by sitting next to Bob.
David would gain 41 happiness units by sitting next to Carol.";

            assert_eq!(part_1(input).unwrap(), 330);
        }
    }
}
