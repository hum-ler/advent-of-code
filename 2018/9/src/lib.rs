use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::VecDeque;

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let Some((players, last_marble)) = input
            .strip_suffix(" points")
            .and_then(|s| s.split_once(" players; last marble is worth "))
        else {
            return Err(anyhow!(
                "Cannot split input into players and last marble: {}",
                input
            ));
        };

        let players = players.parse()?;
        let last_marble = last_marble.parse()?;

        winning_score(players, last_marble)
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let Some((players, last_marble)) = input
            .strip_suffix(" points")
            .and_then(|s| s.split_once(" players; last marble is worth "))
        else {
            return Err(anyhow!(
                "Cannot split input into players and last marble: {}",
                input
            ));
        };

        let players = players.parse()?;
        let last_marble = last_marble.parse::<u32>()?;

        winning_score(players, last_marble * 100)
    }

    fn winning_score(players: usize, last_marble: u32) -> Result<u32> {
        let mut circle = VecDeque::new();
        circle.push_back(0);

        let mut scores = vec![0; players];
        for (marble, player) in (1..=last_marble).zip((0..players).cycle()) {
            match marble {
                marble if marble.is_multiple_of(23) => {
                    circle.rotate_right(7);

                    let Some(popped_marble) = circle.pop_front() else {
                        return Err(anyhow!("Cannot pop marble 7 places ahead"));
                    };

                    scores[player] += marble + popped_marble;
                }
                1 => circle.push_front(marble),
                marble => {
                    circle.rotate_left(2);
                    circle.push_front(marble);
                }
            }
        }

        scores
            .into_iter()
            .max()
            .ok_or(anyhow!("Cannot find winning score"))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(winning_score(9, 25).unwrap(), 32);
            assert_eq!(winning_score(10, 1618).unwrap(), 8317);
            assert_eq!(winning_score(13, 7999).unwrap(), 146373);
            assert_eq!(winning_score(17, 1104).unwrap(), 2764);
            assert_eq!(winning_score(21, 6111).unwrap(), 54718);
            assert_eq!(winning_score(30, 5807).unwrap(), 37305);
        }
    }
}
