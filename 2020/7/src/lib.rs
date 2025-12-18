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

    use anyhow::{Result, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let bag_content = parse_input_into_bag_content(input)?;

        Ok(count_bags_containing_shiny_gold(&bag_content))
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let bag_content = parse_input_into_bag_content(input)?;

        Ok(count_content_of_shiny_gold(&bag_content))
    }

    /// [parent_colour => [(child_colour, quantity)]]
    type BagContent<'a> = HashMap<&'a str, Vec<(&'a str, u32)>>;

    fn parse_input_into_bag_content(input: &str) -> Result<BagContent<'_>> {
        let mut bag_content: BagContent = Default::default();

        for line in input.lines() {
            let Some((parent_colour, content)) = line
                .strip_suffix('.')
                .and_then(|s| s.split_once(" bags contain "))
            else {
                bail!(
                    "Cannot split input into parent colour and content: {}",
                    line
                );
            };

            if content == "no other bags" {
                continue;
            }

            for token in content.split_terminator(", ") {
                let Some((quantity_child_colour, _)) = token.split_once(" bag") else {
                    bail!(
                        "Cannot extract quantity and child colour from input: {}",
                        token
                    );
                };

                let Some((quantity, child_colour)) = quantity_child_colour.split_once(' ') else {
                    bail!(
                        "Cannot split input into quantity and child colour: {}",
                        quantity_child_colour
                    );
                };

                let quantity = quantity.parse()?;

                bag_content
                    .entry(parent_colour)
                    .or_default()
                    .push((child_colour, quantity));
            }
        }

        Ok(bag_content)
    }

    /// Counts the bag colours that contain (either directly or recursively) at least one "shiny
    /// gold" bag.
    fn count_bags_containing_shiny_gold(bag_content: &BagContent) -> usize {
        let mut cache = HashMap::new();

        // "shiny gold" must not contain itself, or it will be an infinite loop.
        cache.entry("shiny gold").or_insert(false);

        bag_content
            .keys()
            .filter(|&colour| contains_shiny_gold(colour, bag_content, &mut cache))
            .count()
    }

    /// Checks whether a bag of the given colour contains (either directly or recursively) at least
    /// one "shiny gold" bag.
    fn contains_shiny_gold<'a>(
        colour: &&'a str,
        bag_content: &BagContent<'a>,
        cache: &mut HashMap<&'a str, bool>,
    ) -> bool {
        if cache.contains_key(colour) {
            return cache[colour];
        }

        if !bag_content.contains_key(colour) {
            return *cache.entry(*colour).or_insert(false);
        }

        if bag_content[colour]
            .iter()
            .any(|(child_colour, _)| *child_colour == "shiny gold")
        {
            return *cache.entry(*colour).or_insert(true);
        }

        let content_search = bag_content[colour]
            .iter()
            .any(|(child_colour, _)| contains_shiny_gold(child_colour, bag_content, cache));

        *cache.entry(*colour).or_insert(content_search)
    }

    /// Counts the total quantity of the content of one shiny gold bag.
    fn count_content_of_shiny_gold(bag_content: &BagContent) -> u32 {
        let mut cache = HashMap::new();

        count_content(&"shiny gold", bag_content, &mut cache)
    }

    /// Counts the total quantity of the content of a bag of the given colour.
    fn count_content<'a>(
        colour: &&'a str,
        bag_content: &BagContent<'a>,
        cache: &mut HashMap<&'a str, u32>,
    ) -> u32 {
        if cache.contains_key(colour) {
            return cache[colour];
        }

        if !bag_content.contains_key(colour) {
            return *cache.entry(*colour).or_insert(0);
        }

        let content_count = bag_content[colour]
            .iter()
            .map(|(child_colour, quantity)| {
                quantity * (1 + count_content(child_colour, bag_content, cache))
            })
            .sum::<u32>();

        *cache.entry(*colour).or_insert(content_count)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"light red bags contain 1 bright white bag, 2 muted yellow bags.
dark orange bags contain 3 bright white bags, 4 muted yellow bags.
bright white bags contain 1 shiny gold bag.
muted yellow bags contain 2 shiny gold bags, 9 faded blue bags.
shiny gold bags contain 1 dark olive bag, 2 vibrant plum bags.
dark olive bags contain 3 faded blue bags, 4 dotted black bags.
vibrant plum bags contain 5 faded blue bags, 6 dotted black bags.
faded blue bags contain no other bags.
dotted black bags contain no other bags.";

            assert_eq!(part_1(input).unwrap(), 4);
        }

        #[test]
        fn example_2_a() {
            let input = r"light red bags contain 1 bright white bag, 2 muted yellow bags.
dark orange bags contain 3 bright white bags, 4 muted yellow bags.
bright white bags contain 1 shiny gold bag.
muted yellow bags contain 2 shiny gold bags, 9 faded blue bags.
shiny gold bags contain 1 dark olive bag, 2 vibrant plum bags.
dark olive bags contain 3 faded blue bags, 4 dotted black bags.
vibrant plum bags contain 5 faded blue bags, 6 dotted black bags.
faded blue bags contain no other bags.
dotted black bags contain no other bags.";

            assert_eq!(part_2(input).unwrap(), 32);
        }

        #[test]
        fn example_2_b() {
            let input = r"shiny gold bags contain 2 dark red bags.
dark red bags contain 2 dark orange bags.
dark orange bags contain 2 dark yellow bags.
dark yellow bags contain 2 dark green bags.
dark green bags contain 2 dark blue bags.
dark blue bags contain 2 dark violet bags.
dark violet bags contain no other bags.";

            assert_eq!(part_2(input).unwrap(), 126);
        }
    }
}
