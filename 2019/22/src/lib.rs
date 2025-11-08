use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::str::FromStr;

    use anyhow::{Context, Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        shuffle(input, 10007, 1)?
            .into_iter()
            .position(|card| card == 2019)
            .context("Cannot find card 2019")
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        shuffle(input, 119315717514047, 101741582076661)?
            .into_iter()
            .position(|card| card == 2019)
            .context("Cannot find card 2019")
    }

    enum Technique {
        DealIntoNewStack,
        Cut(isize),
        DealWithIncrement(usize),
    }

    impl FromStr for Technique {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            if s == "deal into new stack" {
                Ok(Self::DealIntoNewStack)
            } else if let Some(n) = s.strip_prefix("cut ") {
                let n = n.parse()?;

                Ok(Self::Cut(n))
            } else if let Some(n) = s.strip_prefix("deal with increment ") {
                let n = n.parse()?;

                Ok(Self::DealWithIncrement(n))
            } else {
                Err(anyhow!("Invalid technique: {}", s))
            }
        }
    }

    fn shuffle(techniques: &str, deck_size: u64, cycles: usize) -> Result<Vec<u64>> {
        let techniques = techniques
            .lines()
            .map(str::parse)
            .collect::<Result<Vec<_>>>()?;

        let mut deck = (0..deck_size).collect::<Vec<_>>();

        for _ in 0..cycles {
            for technique in &techniques {
                deck = match technique {
                    Technique::DealIntoNewStack => deal_into_new_stack(deck),
                    Technique::Cut(n) => cut_n(deck, *n),
                    Technique::DealWithIncrement(n) => deal_with_increment_n(deck, *n),
                }
            }
        }

        Ok(deck)
    }

    fn deal_into_new_stack(mut deck: Vec<u64>) -> Vec<u64> {
        let len = deck.len();

        for index in 0..len / 2 {
            deck.swap(index, len - 1 - index);
        }

        deck
    }

    fn cut_n(mut deck: Vec<u64>, n: isize) -> Vec<u64> {
        let len = deck.len();

        if n < 0 {
            deck.rotate_right(n.unsigned_abs() % len);
        } else {
            deck.rotate_left(n.unsigned_abs() % len);
        }

        deck
    }

    fn deal_with_increment_n(deck: Vec<u64>, n: usize) -> Vec<u64> {
        let len = deck.len();

        let mut new_order = (0..len)
            .map(|index| (index * n) % len)
            .zip(deck)
            .collect::<Vec<_>>();
        new_order.sort_unstable_by_key(|(index, _)| *index);

        new_order.into_iter().unzip::<_, _, Vec<_>, Vec<_>>().1
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1_a() {
            let input = r"deal with increment 7
deal into new stack
deal into new stack";

            assert_eq!(
                shuffle(input, 10, 1).unwrap(),
                [0, 3, 6, 9, 2, 5, 8, 1, 4, 7]
            );
        }

        #[test]
        fn example_1_b() {
            let input = r"cut 6
deal with increment 7
deal into new stack";

            assert_eq!(
                shuffle(input, 10, 1).unwrap(),
                [3, 0, 7, 4, 1, 8, 5, 2, 9, 6]
            );
        }

        #[test]
        fn example_1_c() {
            let input = r"deal with increment 7
deal with increment 9
cut -2";

            assert_eq!(
                shuffle(input, 10, 1).unwrap(),
                [6, 3, 0, 7, 4, 1, 8, 5, 2, 9]
            );
        }

        #[test]
        fn example_1_d() {
            let input = r"deal into new stack
cut -2
deal with increment 7
cut 8
cut -4
deal with increment 7
cut 3
deal with increment 9
deal with increment 3
cut -1";

            assert_eq!(
                shuffle(input, 10, 1).unwrap(),
                [9, 2, 5, 8, 1, 4, 7, 0, 3, 6]
            );
        }

        #[test]
        fn test_1_a() {
            assert_eq!(
                deal_into_new_stack(vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
                [9, 8, 7, 6, 5, 4, 3, 2, 1, 0]
            );
        }

        #[test]
        fn test_1_b() {
            assert_eq!(
                cut_n(vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9], 3),
                [3, 4, 5, 6, 7, 8, 9, 0, 1, 2]
            );
            assert_eq!(
                cut_n(vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9], -4),
                [6, 7, 8, 9, 0, 1, 2, 3, 4, 5]
            );
        }

        #[test]
        fn test_1_c() {
            assert_eq!(
                deal_with_increment_n(vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9], 3),
                [0, 7, 4, 1, 8, 5, 2, 9, 6, 3]
            );
        }
    }
}
