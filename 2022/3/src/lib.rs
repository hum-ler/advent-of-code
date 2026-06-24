use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::HashSet;

    use anyhow::{Context, Result, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let intersections = input
            .lines()
            .map(find_compartment_intersection)
            .collect::<Result<Vec<_>>>()?;

        intersections
            .into_iter()
            .map(item_priority)
            .sum::<Option<_>>()
            .context("Cannot convert every intersection into priority")
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let intersections = input
            .lines()
            .collect::<Vec<_>>()
            .chunks(3)
            .map(find_group_intersection)
            .collect::<Result<Vec<_>>>()?;

        intersections
            .into_iter()
            .map(item_priority)
            .sum::<Option<_>>()
            .context("Cannot convert every intersection into priority")
    }

    /// Finds the common item type between the left and right compartments of a rucksack.
    fn find_compartment_intersection(rucksack: &str) -> Result<char> {
        // Split the rucksack into 2 equal parts.
        let items = rucksack.chars().collect::<Vec<_>>();
        let len = items.len();
        if len & 1 != 0 {
            bail!("Each rucksack must divide equally into 2 compartments");
        }

        let left_set = items[..len / 2].iter().collect::<HashSet<_>>();
        let right_set = items[len / 2..].iter().collect::<HashSet<_>>();

        // Find the intersection.
        let intersection = left_set.intersection(&right_set).collect::<Vec<_>>();
        if intersection.len() != 1 {
            bail!("Intesection is not exactly one element: {:?}", intersection);
        }

        Ok(**intersection[0])
    }

    /// Finds the common item type amongst 3 rucksacks.
    fn find_group_intersection(rucksacks: &[&str]) -> Result<char> {
        if rucksacks.len() != 3 {
            bail!("Each group must have exactly 3 rucksacks");
        }

        let set_1 = rucksacks[0].chars().collect::<HashSet<_>>();
        let set_2 = rucksacks[1].chars().collect::<HashSet<_>>();
        let set_3 = rucksacks[2].chars().collect::<HashSet<_>>();

        let intersection = set_1
            .intersection(&set_2)
            .copied()
            .collect::<HashSet<_>>()
            .intersection(&set_3)
            .copied()
            .collect::<Vec<_>>();
        if intersection.len() != 1 {
            bail!("Intesection is not exactly one element: {:?}", intersection);
        }

        Ok(intersection[0])
    }

    /// Maps the given item type to its priority value.
    fn item_priority(item: char) -> Option<u32> {
        if !item.is_alphabetic() {
            return None;
        }

        if item.is_lowercase() {
            Some((item as u8 - b'a') as u32 + 1)
        } else {
            Some((item as u8 - b'A') as u32 + 27)
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"vJrwpWtwJgWrhcsFMMfFFhFp
jqHRNqRjqzjGDLGLrsFMfFZSrLrFZsSL
PmmdzqPrVvPwwTWBwg
wMqvLMZHhHMvwLHjbvcjnnSBnvTQFn
ttgJtRGJQctTZtZT
CrZsJsPPZsGzwwsLwLmpwMDw";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 157);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 70);
        }
    }
}
