use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{cmp::Ordering, collections::HashMap};

    use anyhow::{Context, Result, anyhow, bail};
    use itertools::Itertools;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let bids = input
            .lines()
            .map(str::parse::<Bid>)
            .collect::<Result<Vec<_>>>()?;

        let mut classified_bids = bids
            .iter()
            .map(|bid| (bid, HandType::classify(&bid.hand)))
            .collect::<Vec<_>>();

        classified_bids.sort_unstable_by(|a, b| {
            let (bid_a, hand_type_a) = a;
            let (bid_b, hand_type_b) = b;

            match hand_type_a.cmp(hand_type_b) {
                Ordering::Equal => second_ord(&bid_a.hand, &bid_b.hand),
                ord => ord,
            }
        });

        Ok(classified_bids
            .into_iter()
            .enumerate()
            .map(|(order, (bid, _))| (order + 1) * bid.amount as usize)
            .sum())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let bids = input
            .lines()
            .map(str::parse::<Bid>)
            .collect::<Result<Vec<_>>>()?;

        let mut classified_bids = bids
            .iter()
            .map(|bid| {
                let hand = replace_jacks_with_jokers(bid.hand);

                Ok((classify_with_jokers(&hand)?, hand, bid.amount))
            })
            .collect::<Result<Vec<_>>>()?;

        classified_bids.sort_unstable_by(|a, b| {
            let (hand_type_a, hand_a, _) = a;
            let (hand_type_b, hand_b, _) = b;

            match hand_type_a.cmp(hand_type_b) {
                Ordering::Equal => second_ord(hand_a, hand_b),
                ord => ord,
            }
        });

        Ok(classified_bids
            .into_iter()
            .enumerate()
            .map(|(order, (_, _, amount))| (order + 1) * amount as usize)
            .sum())
    }

    #[derive(Clone, Copy, Eq, Hash, Ord, PartialEq, PartialOrd)]
    enum Card {
        Joker,
        Two,
        Three,
        Four,
        Five,
        Six,
        Seven,
        Eight,
        Nine,
        Ten,
        Jack,
        Queen,
        King,
        Ace,
    }

    impl TryFrom<char> for Card {
        type Error = anyhow::Error;

        fn try_from(value: char) -> std::result::Result<Self, Self::Error> {
            match value {
                'A' => Ok(Self::Ace),
                'K' => Ok(Self::King),
                'Q' => Ok(Self::Queen),
                'J' => Ok(Self::Jack),
                'T' => Ok(Self::Ten),
                '9' => Ok(Self::Nine),
                '8' => Ok(Self::Eight),
                '7' => Ok(Self::Seven),
                '6' => Ok(Self::Six),
                '5' => Ok(Self::Five),
                '4' => Ok(Self::Four),
                '3' => Ok(Self::Three),
                '2' => Ok(Self::Two),
                _ => Err(anyhow!("Invalid card: {}", value)),
            }
        }
    }

    #[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
    enum HandType {
        HighCard,
        OnePair,
        TwoPair,
        ThreeOfAKind,
        FullHouse,
        FourOfAKind,
        FiveOfAKind,
    }

    impl HandType {
        /// Classifies a [Hand] into its [HandType].
        fn classify(hand: &Hand) -> Self {
            let mut counts: HashMap<Card, usize> = Default::default();

            hand.iter()
                .for_each(|card| *counts.entry(*card).or_default() += 1);

            let mut counts = counts.into_values().collect::<Vec<_>>();

            counts.sort_unstable();

            match counts.as_slice() {
                [1, 1, 1, 1, 1] => Self::HighCard,
                [1, 1, 1, 2] => Self::OnePair,
                [1, 2, 2] => Self::TwoPair,
                [1, 1, 3] => Self::ThreeOfAKind,
                [2, 3] => Self::FullHouse,
                [1, 4] => Self::FourOfAKind,
                [5] => Self::FiveOfAKind,
                _ => unreachable!(),
            }
        }
    }

    type Hand = [Card; 5];

    #[derive(Eq, PartialEq)]
    struct Bid {
        hand: [Card; 5],
        amount: u32,
    }

    impl std::str::FromStr for Bid {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((hand, amount)) = s.split_once(' ') else {
                bail!("Cannot split input into hand and amount: {}", s);
            };

            let hand = hand
                .chars()
                .map(char::try_into)
                .collect::<Result<Vec<_>>>()?
                .try_into()
                .map_err(|v: Vec<_>| {
                    anyhow!("Cannot convert from Vec to array (len = {})", v.len())
                })?;

            let amount = amount.parse()?;

            Ok(Self { hand, amount })
        }
    }

    fn second_ord(hand: &Hand, other: &Hand) -> Ordering {
        match hand[0].cmp(&other[0]) {
            Ordering::Equal => {}
            ord => return ord,
        }

        match hand[1].cmp(&other[1]) {
            Ordering::Equal => {}
            ord => return ord,
        }

        match hand[2].cmp(&other[2]) {
            Ordering::Equal => {}
            ord => return ord,
        }

        match hand[3].cmp(&other[3]) {
            Ordering::Equal => {}
            ord => return ord,
        }

        hand[4].cmp(&other[4])
    }

    /// Replaces all instances of [Card::Jack] in the given [Hand] with [Card::Joker]s.
    fn replace_jacks_with_jokers(mut hand: Hand) -> Hand {
        (0..5).for_each(|index| {
            if hand[index] == Card::Jack {
                hand[index] = Card::Joker;
            }
        });

        hand
    }

    /// Classifies the given [Hand] by considering [Card::Joker]s as wildcards.
    fn classify_with_jokers(hand: &Hand) -> Result<HandType> {
        if !hand.contains(&Card::Joker) {
            return Ok(HandType::classify(hand));
        }

        let mut possible_hand_types = (0..5)
            .map(|index| {
                if hand[index] == Card::Joker {
                    // The replacement will never be a Jack because there will always be another
                    // card (that is not Jack) that we can pair- or higher with.
                    vec![
                        Card::Two,
                        Card::Three,
                        Card::Four,
                        Card::Five,
                        Card::Six,
                        Card::Seven,
                        Card::Eight,
                        Card::Nine,
                        Card::Ten,
                        Card::Queen,
                        Card::King,
                        Card::Ace,
                    ]
                } else {
                    vec![hand[index]]
                }
            })
            .multi_cartesian_product()
            .map(|hand| HandType::classify(&std::array::from_fn(|i| hand[i])))
            .collect::<Vec<_>>();

        possible_hand_types.sort_unstable();

        possible_hand_types
            .last()
            .copied()
            .context("Cannot get highest ranking HandType")
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "32T3K 765
T55J5 684
KK677 28
KTJJT 220
QQQJA 483";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 6440);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 5905);
        }
    }
}
