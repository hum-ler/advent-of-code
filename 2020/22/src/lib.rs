use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::{HashSet, VecDeque};

    use anyhow::{Context, Result, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let decks = parse_input_into_decks(input)?;

        let winning_deck = combat(decks)?;

        calculate_score(winning_deck)
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let decks = parse_input_into_decks(input)?;

        let (Winner::Player1(winning_deck) | Winner::Player2(winning_deck)) =
            recursive_combat(decks)?;

        calculate_score(winning_deck)
    }

    fn parse_input_into_decks(input: &str) -> Result<(VecDeque<u8>, VecDeque<u8>)> {
        let (deck_1, deck_2) = input
            .split_once("\n\n")
            .with_context(|| format!("Cannot split input into decks 1 and 2: {}", input))?;
        if !deck_1.starts_with("Player 1:") {
            bail!("Invalid Player 1 input: {}", deck_1);
        }
        if !deck_2.starts_with("Player 2:") {
            bail!("Invalid Player 2 input: {}", deck_2);
        }

        let deck_1 = deck_1
            .lines()
            .skip(1)
            .map(str::parse)
            .collect::<Result<VecDeque<_>, _>>()?;
        let deck_2 = deck_2
            .lines()
            .skip(1)
            .map(str::parse)
            .collect::<Result<VecDeque<_>, _>>()?;

        Ok((deck_1, deck_2))
    }

    enum Winner {
        Player1(VecDeque<u8>),
        Player2(VecDeque<u8>),
    }

    fn combat(decks: (VecDeque<u8>, VecDeque<u8>)) -> Result<VecDeque<u8>> {
        let (mut deck_1, mut deck_2) = decks;

        while !deck_1.is_empty() && !deck_2.is_empty() {
            let top_1 = deck_1.pop_front().context("Cannot pop deck 1")?;
            let top_2 = deck_2.pop_front().context("Cannot pop deck 2")?;

            if top_1 > top_2 {
                deck_1.push_back(top_1);
                deck_1.push_back(top_2);
            } else {
                deck_2.push_back(top_2);
                deck_2.push_back(top_1);
            }
        }

        if deck_1.is_empty() {
            Ok(deck_2)
        } else {
            Ok(deck_1)
        }
    }

    fn calculate_score(winning_deck: VecDeque<u8>) -> Result<usize> {
        if winning_deck.is_empty() {
            bail!("Winning deck is empty");
        }

        Ok(winning_deck
            .iter()
            .enumerate()
            .map(|(index, card)| *card as usize * (winning_deck.len() - index))
            .sum())
    }

    fn recursive_combat(decks: (VecDeque<u8>, VecDeque<u8>)) -> Result<Winner> {
        let (mut deck_1, mut deck_2) = decks;

        let mut history = HashSet::new();

        while !deck_1.is_empty() && !deck_2.is_empty() {
            // If we've seen this before in this game, Player 1 wins.
            if !history.insert((deck_1.clone(), deck_2.clone())) {
                return Ok(Winner::Player1(Default::default()));
            }

            let top_1 = deck_1.pop_front().context("Cannot pop deck 1")?;
            let top_2 = deck_2.pop_front().context("Cannot pop deck 2")?;

            let winner = if top_1 as usize <= deck_1.len() && top_2 as usize <= deck_2.len() {
                // If both players have enough cards, recurse.
                let inner_deck_1 = deck_1.iter().take(top_1 as usize).copied().collect();
                let inner_deck_2 = deck_2.iter().take(top_2 as usize).copied().collect();

                recursive_combat((inner_deck_1, inner_deck_2))?

            // Otherwise, resolve normally.
            } else if top_1 > top_2 {
                Winner::Player1(Default::default())
            } else {
                Winner::Player2(Default::default())
            };

            match winner {
                Winner::Player1(_) => {
                    deck_1.push_back(top_1);
                    deck_1.push_back(top_2);
                }
                Winner::Player2(_) => {
                    deck_2.push_back(top_2);
                    deck_2.push_back(top_1);
                }
            }
        }

        if deck_1.is_empty() {
            Ok(Winner::Player2(deck_2))
        } else {
            Ok(Winner::Player1(deck_1))
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"Player 1:
9
2
6
3
1

Player 2:
5
8
4
7
10";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 306);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 291);
        }
    }
}
