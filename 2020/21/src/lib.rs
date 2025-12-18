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

    use anyhow::{Context, Result};
    use itertools::Itertools;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let foods = input
            .lines()
            .map(Food::try_from)
            .collect::<Result<Vec<_>>>()?;

        let ingredients_to_allergens = map_ingredients_to_allergens(&foods)?;

        Ok(foods
            .into_iter()
            .map(|food| {
                food.ingredients
                    .iter()
                    .filter(|&ingredient| !ingredients_to_allergens.contains_key(ingredient))
                    .count()
            })
            .sum())
    }

    pub(super) fn part_2(input: &str) -> Result<String> {
        let foods = input
            .lines()
            .map(Food::try_from)
            .collect::<Result<Vec<_>>>()?;

        let ingredients_to_allergens = map_ingredients_to_allergens(&foods)?;

        Ok(itertools::Itertools::intersperse_with(
            ingredients_to_allergens
                .into_iter()
                .sorted_unstable_by_key(|t| t.1)
                .map(|t| t.0),
            || ",",
        )
        .collect())
    }

    struct Food<'a> {
        ingredients: HashSet<&'a str>,
        allergens: HashSet<&'a str>,
    }

    impl<'a> TryFrom<&'a str> for Food<'a> {
        type Error = anyhow::Error;

        fn try_from(value: &'a str) -> std::result::Result<Self, Self::Error> {
            let (ingredients, allergens) = value
                .strip_suffix(')')
                .and_then(|s| s.split_once(" (contains "))
                .with_context(|| {
                    format!(
                        "Cannot split input into ingredients and allergens: {}",
                        value
                    )
                })?;

            let ingredients = ingredients.split_whitespace().collect();
            let allergens = allergens.split_terminator(", ").collect();

            Ok(Self {
                ingredients,
                allergens,
            })
        }
    }

    fn map_ingredients_to_allergens<'a>(foods: &[Food<'a>]) -> Result<HashMap<&'a str, &'a str>> {
        // {ingredient -> allergen}
        let mut confirmed: HashMap<&str, &str> = Default::default();

        // {allergen -> possible_ingredients}
        let mut candidates: HashMap<&str, HashSet<&str>> = Default::default();

        // Init candidates by combining info from different foods.
        foods.iter().for_each(|food| {
            food.allergens.iter().for_each(|allergen| {
                candidates
                    .entry(*allergen)
                    // Retain the intersection.
                    .and_modify(|set| {
                        set.retain(|ingredient| food.ingredients.contains(ingredient))
                    })
                    .or_insert(food.ingredients.clone());
            });
        });

        // Iteratively check whether there is only one possibility left. Move these from candidates
        // to confirmed.
        while !candidates.is_empty() {
            let new_confirmations = candidates
                .extract_if(|_, set| set.len() <= 1)
                .map(|(allergen, set)| {
                    Ok((
                        set.into_iter().next().with_context(|| {
                            format!("Out of candidates for allergen: {}", allergen)
                        })?,
                        allergen,
                    ))
                })
                .collect::<Result<Vec<_>>>()?;

            confirmed.extend(new_confirmations);

            candidates
                .values_mut()
                .for_each(|set| set.retain(|ingredient| !confirmed.contains_key(ingredient)));
        }

        Ok(confirmed)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"mxmxvkd kfcds sqjhc nhms (contains dairy, fish)
trh fvjkl sbzzf mxmxvkd (contains dairy)
sqjhc fvjkl (contains soy)
sqjhc mxmxvkd sbzzf (contains fish)";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 5);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), "mxmxvkd,sqjhc,fvjkl");
        }
    }
}
