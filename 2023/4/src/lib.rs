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

    use anyhow::{Context, Result, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let cards = input
            .lines()
            .map(str::parse::<Card>)
            .collect::<Result<Vec<_>>>()?;

        cards.iter().map(Card::points).sum()
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let cards = input
            .lines()
            .map(str::parse::<Card>)
            .collect::<Result<Vec<_>>>()?;

        let mut cache = Default::default();

        cards
            .iter()
            .map(|card| count_total_cards(card.id, &cards, &mut cache))
            .sum::<Option<_>>()
            .context("Cannot count total num of orig + generated cards")
    }

    struct Card {
        id: usize,
        winning_nums: HashSet<u32>,
        nums: Vec<u32>,
    }

    impl std::str::FromStr for Card {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((id, (winning_nums, nums))) = s
                .strip_prefix("Card ")
                .and_then(|s| s.split_once(": "))
                .and_then(|(id, s)| Some((id, s.split_once(" | ")?)))
            else {
                bail!("Cannot split input into id, winning- and nums: {}", s);
            };

            let id = id.trim().parse()?;

            let winning_nums = winning_nums
                .split_whitespace()
                .map(str::parse)
                .collect::<Result<HashSet<_>, _>>()?;

            let nums = nums
                .split_whitespace()
                .map(str::parse)
                .collect::<Result<Vec<_>, _>>()?;

            Ok(Self {
                id,
                winning_nums,
                nums,
            })
        }
    }

    impl Card {
        /// Counts the num of [Card::nums] that also fall inside [Card::winning_nums].
        fn count_matching_nums(&self) -> usize {
            self.nums
                .iter()
                .filter(|&num| self.winning_nums.contains(num))
                .count()
        }

        fn points(&self) -> Result<u32> {
            let matching_nums: u32 = self.count_matching_nums().try_into()?;

            match matching_nums.checked_sub(1) {
                Some(pow) => Ok(2u32.pow(pow)),
                None => Ok(0),
            }
        }
    }

    /// Counts the total number of [Card]s you will eventually have, by counting the winnings for
    /// the given [Card::id].
    ///
    /// Returns 1 (i.e. the original card itself) if `id` does not win any more cards.
    fn count_total_cards(
        id: usize,
        cards: &[Card],
        cache: &mut HashMap<usize, Option<usize>>,
    ) -> Option<usize> {
        if let Some(cached) = cache.get(&id) {
            return *cached;
        }

        let matching_nums = cards.get(id.checked_sub(1)?)?.count_matching_nums();

        let total_cards = (0..=matching_nums)
            .map(|inc| {
                if inc == 0 {
                    Some(1) // this card itself
                } else {
                    count_total_cards(id.checked_add(inc)?, cards, cache)
                }
            })
            .sum();

        *cache.entry(id).or_insert(total_cards)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "Card 1: 41 48 83 86 17 | 83 86  6 31 17  9 48 53
Card 2: 13 32 20 16 61 | 61 30 68 82 17 32 24 19
Card 3:  1 21 53 59 44 | 69 82 63 72 16 21 14  1
Card 4: 41 92 73 84 69 | 59 84 76 51 58  5 54 83
Card 5: 87 83 26 28 32 | 88 30 70 12 93 22 82 36
Card 6: 31 18 13 56 72 | 74 77 10 23 35 67 36 11";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 13);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 30);
        }
    }
}
