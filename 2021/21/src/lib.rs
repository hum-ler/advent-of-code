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

    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let (mut player_1, mut player_2) = parse_input_into_players(input)?;

        let mut die_iter = (1..=100).cycle();
        let mut die_rolls = 0u32;
        let mut next_turn_is_player_1 = true;

        while player_1.score < 1000 && player_2.score < 1000 {
            if next_turn_is_player_1 {
                player_1.advance(die_iter.by_ref().take(3).sum())?;
            } else {
                player_2.advance(die_iter.by_ref().take(3).sum())?;
            }

            die_rolls = die_rolls
                .checked_add(3)
                .ok_or_else(|| anyhow!("Overflow when increasing die rolls"))?;

            next_turn_is_player_1 = !next_turn_is_player_1;
        }

        if player_1.score >= 1000 {
            Ok(die_rolls * player_2.score)
        } else {
            Ok(die_rolls * player_1.score)
        }
    }

    pub(super) fn part_2(input: &str) -> Result<u64> {
        let (player_1, player_2) = parse_input_into_players(input)?;

        let state = State {
            player_1,
            player_2,
            next_turn_is_player_1: true,
        };

        let (player_1_wins, player_2_wins) = count_wins(state, &mut Default::default())?;

        if player_1_wins > player_2_wins {
            Ok(player_1_wins)
        } else {
            Ok(player_2_wins)
        }
    }

    #[derive(Clone, Copy, Eq, Hash, PartialEq)]
    struct Player {
        /// 0-based position of the pawn.
        pos: u32,

        score: u32,
    }

    impl Player {
        /// Creates a new [Player] using the 1-based starting space of the pawn.
        fn try_new(starting_space: u32) -> Result<Self> {
            let Some(pos) = starting_space.checked_sub(1) else {
                bail!("pos underflow");
            };

            Ok(Self { pos, score: 0 })
        }

        /// Advances [Player::pos] by `n` spaces.
        fn advance(&mut self, n: u32) -> Result<()> {
            self.pos = (self.pos + n) % 10;

            self.score = self
                .score
                .checked_add(self.pos + 1)
                .ok_or_else(|| anyhow!("Overflow when advancing score"))?;

            Ok(())
        }
    }

    fn parse_input_into_players(input: &str) -> Result<(Player, Player)> {
        let players = input
            .lines()
            .map(|line| {
                if line.starts_with("Player ")
                    && let Some((_, pos)) = line.rsplit_once(' ')
                {
                    Player::try_new(pos.parse()?)
                } else {
                    Err(anyhow!("Invalid player: {}", line))
                }
            })
            .collect::<Result<Vec<_>>>()?;
        if players.len() != 2 {
            bail!("Incorrect player count: {}", players.len());
        }

        Ok((players[0], players[1]))
    }

    /// Frequency table for the sum of 3D3.
    ///
    /// Note that we are using this because during each player turn, we must roll all 3 dice, sum up
    /// the total before advancing the pawn.
    ///
    /// [(sum, freq)]
    const FREQ_TABLE_3D3: [(u32, u64); 7] = [
        (3, 1), // 111
        (4, 3), // 211, 121, 112
        (5, 6), // 221, 212, 122, 311, 131, 113
        (6, 7), // 222, 123, 132, 213, 231, 321, 312
        (7, 6), // 223, 232, 322, 331, 313, 133
        (8, 3), // 332, 323, 233
        (9, 1), // 333
    ];

    #[derive(Clone, Copy, Eq, Hash, PartialEq)]
    struct State {
        player_1: Player,
        player_2: Player,
        next_turn_is_player_1: bool,
    }

    /// Counts the total wins across all universes for player 1 and player 2.
    fn count_wins(state: State, cache: &mut HashMap<State, (u64, u64)>) -> Result<(u64, u64)> {
        if let Some(cached) = cache.get(&state) {
            return Ok(*cached);
        }

        assert!(state.player_1.score < 21 && state.player_2.score < 21);

        let Some(Ok(wins)) = FREQ_TABLE_3D3
            .into_iter()
            .map(|(sum, freq)| {
                let mut next_state = State {
                    next_turn_is_player_1: !state.next_turn_is_player_1,
                    ..state
                };

                if state.next_turn_is_player_1 {
                    next_state.player_1.advance(sum)?;
                } else {
                    next_state.player_2.advance(sum)?;
                }

                if next_state.player_1.score >= 21 {
                    Ok((freq, 0))
                } else if next_state.player_2.score >= 21 {
                    Ok((0, freq))
                } else {
                    count_wins(next_state, cache).and_then(|(a, b)| {
                        Ok((
                            a.checked_mul(freq)
                                .ok_or_else(|| anyhow!("Overflow when multiplying wins"))?,
                            b.checked_mul(freq)
                                .ok_or_else(|| anyhow!("Overflow when multiplying wins"))?,
                        ))
                    })
                }
            })
            // Sum up all the wins.
            .reduce(|acc, wins| {
                acc.and_then(|(acc_a, acc_b)| {
                    wins.and_then(|(wins_a, wins_b)| {
                        Ok((
                            acc_a
                                .checked_add(wins_a)
                                .ok_or_else(|| anyhow!("Overflow when summing wins"))?,
                            acc_b
                                .checked_add(wins_b)
                                .ok_or_else(|| anyhow!("Overflow when summing wins"))?,
                        ))
                    })
                })
            })
        else {
            bail!("Cannot sum up wins");
        };

        Ok(*cache.entry(state).or_insert(wins))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "Player 1 starting position: 4
Player 2 starting position: 8";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 739785);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 444356092776315);
        }
    }
}
