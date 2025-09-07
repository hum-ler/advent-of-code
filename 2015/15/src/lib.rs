use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{collections::HashMap, str::FromStr};

    use anyhow::{Context, Result, bail};
    use itertools::Itertools;

    pub(super) fn part_1(input: &str) -> Result<i32> {
        let ingredients = input.lines().map(str::parse).collect::<Result<Vec<_>>>()?;

        best_cookie(ingredients)
    }

    pub(super) fn part_2(input: &str) -> Result<i32> {
        let ingredients = input.lines().map(str::parse).collect::<Result<Vec<_>>>()?;

        best_cookie_500_calorie(ingredients)
    }

    #[derive(Clone, Copy, Default, Eq, Hash, PartialEq)]
    struct Ingredient {
        capacity: i32,
        durability: i32,
        flavour: i32,
        texture: i32,
        calories: i32,
    }

    impl FromStr for Ingredient {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let properties = s
                .split_terminator(", ")
                .filter_map(|token| token.rsplit_once(" "))
                .map(|(_, value)| value.parse::<i32>())
                .collect::<Result<Vec<_>, _>>()?;
            if properties.len() != 5 {
                bail!("Cannot parse input: {}", s);
            }

            Ok(Self {
                capacity: properties[0],
                durability: properties[1],
                flavour: properties[2],
                texture: properties[3],
                calories: properties[4],
            })
        }
    }

    /// ingredient -> amount_in_teaspoons
    type Mix<'a> = HashMap<&'a Ingredient, i32>;

    /// Finds the highest score for a 100-teaspoon cookie (mix of ingredients).
    fn best_cookie(ingredients: Vec<Ingredient>) -> Result<i32> {
        // Difference mixes can have the same score, so we have to keep all the mixes with the best
        // score.
        let mut optimal_mixes = vec![
            // Initialise to an empty mix.
            ingredients
                .iter()
                .zip([0].into_iter().cycle())
                .collect::<Mix>(),
        ];

        // Build up to 100 teaspoonful of optimal ingredient mix.
        for _ in 0..100 {
            optimal_mixes = add_teaspoon(optimal_mixes);
        }

        Ok(mix_score(
            optimal_mixes
                .first()
                .context("Cannot find any optimal mix at 100 teaspoons")?,
        ))
    }

    /// Builds upon the optimal mix by adding one more teaspoon of ingredient.
    fn add_teaspoon(prev_optimal_mixes: Vec<Mix>) -> Vec<Mix> {
        prev_optimal_mixes
            .into_iter()
            .flat_map(|mix| {
                let mut candidate_mixes = Vec::new();

                for ingredient in mix.keys() {
                    let mut new_mix = mix.clone();
                    new_mix.entry(ingredient).and_modify(|amount| *amount += 1);
                    candidate_mixes.push(new_mix);
                }

                candidate_mixes
            })
            .max_set_by_key(mix_score)
    }

    /// Calculates the score for a [Mix].
    fn mix_score(mix: &Mix) -> i32 {
        let combined_properties = mix.iter().fold([0; 4], |acc, (ingredient, quantity)| {
            [
                acc[0] + ingredient.capacity * quantity,
                acc[1] + ingredient.durability * quantity,
                acc[2] + ingredient.flavour * quantity,
                acc[3] + ingredient.texture * quantity,
            ]
        });

        if combined_properties.iter().any(|property| *property <= 0) {
            0
        } else {
            combined_properties.into_iter().product()
        }
    }

    /// Finds the highest score for a 100-teaspoon cookie (mix of ingredients) that adds up to 500
    /// calories.
    fn best_cookie_500_calorie(ingredients: Vec<Ingredient>) -> Result<i32> {
        list_100_teaspoon_500_calorie_mixes(&ingredients)
            .map(|mix| mix_score(&mix))
            .max()
            .context("Cannot find max score")
    }

    /// Provides an iterator to all mixes that are 100 teaspoons and 500 calories.
    fn list_100_teaspoon_500_calorie_mixes(
        ingredients: &'_ [Ingredient],
    ) -> impl Iterator<Item = Mix<'_>> {
        // Initialise an empty mix.
        let mix = ingredients
            .iter()
            .map(|ingredient| (ingredient, 0))
            .collect::<Mix>();

        let mut desired_mixes = Vec::new();
        find_desired_mixes(mix, ingredients, &mut desired_mixes);

        desired_mixes.into_iter()
    }

    /// Recursively finds all mixes that are 100 teaspoons and 500 calories, storing the results in
    /// desired_mixes.
    fn find_desired_mixes<'a>(
        mix: Mix<'a>,
        ingredients: &'a [Ingredient],
        desired_mixes: &mut Vec<Mix<'a>>,
    ) {
        // Check for termination.
        let mix_amount = mix_amount(&mix);
        let mix_calories = mix_calories(&mix);

        if mix_amount == 100 && mix_calories == 500 {
            // Hit! Store it.
            desired_mixes.push(mix.clone());
        }

        if mix_amount >= 100 || mix_calories >= 500 || ingredients.is_empty() {
            return;
        }

        // Include the first ingredient.
        let mut extended_mix = mix.clone();
        extended_mix
            .entry(&ingredients[0])
            .and_modify(|amount| *amount += 1);
        find_desired_mixes(extended_mix, ingredients, desired_mixes);

        // Exclude the first ingredient.
        find_desired_mixes(mix, &ingredients[1..], desired_mixes);
    }

    /// Calculates the total calories for the given [Mix].
    fn mix_calories(mix: &Mix) -> i32 {
        mix.iter()
            .map(|(ingredient, amount)| ingredient.calories * amount)
            .sum()
    }

    /// Calculates the total amount (in teaspoons) for the given [Mix].
    fn mix_amount(mix: &Mix) -> i32 {
        mix.values().sum()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"Butterscotch: capacity -1, durability -2, flavor 6, texture 3, calories 8
Cinnamon: capacity 2, durability 3, flavor -2, texture -1, calories 3";

            assert_eq!(part_1(input).unwrap(), 62842880);
        }

        #[test]
        fn example_2() {
            let input = r"Butterscotch: capacity -1, durability -2, flavor 6, texture 3, calories 8
Cinnamon: capacity 2, durability 3, flavor -2, texture -1, calories 3";

            assert_eq!(part_2(input).unwrap(), 57600000);
        }
    }
}
