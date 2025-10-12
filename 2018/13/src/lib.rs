use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::{BTreeMap, HashMap};

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<String> {
        let pos = simulate_until_crash(input)?;

        Ok(format!("{},{}", pos.0, pos.1))
    }

    pub(super) fn part_2(input: &str) -> Result<String> {
        let pos = simulate_until_last_cart(input)?;

        Ok(format!("{},{}", pos.0, pos.1))
    }

    /// (x, y)
    type Pos = (usize, usize);

    fn simulate_until_crash(input: &str) -> Result<Pos> {
        let (mut carts, tracks) = parse_input_into_carts_and_tracks(input)?;

        loop {
            let last_known_positions = carts.keys().cloned().collect::<Vec<_>>();
            for pos in last_known_positions {
                if let Some(mut cart) = carts.remove(&pos) {
                    cart.traverse(&tracks)?;

                    if carts.contains_key(&cart.pos) {
                        return Ok(cart.pos);
                    } else {
                        carts.entry(cart.pos).or_insert(cart);
                    }
                }
            }
        }
    }

    fn simulate_until_last_cart(input: &str) -> Result<Pos> {
        let (mut carts, tracks) = parse_input_into_carts_and_tracks(input)?;

        loop {
            let last_known_positions = carts.keys().cloned().collect::<Vec<_>>();
            for pos in last_known_positions {
                if let Some(mut cart) = carts.remove(&pos) {
                    cart.traverse(&tracks)?;

                    if carts.contains_key(&cart.pos) {
                        carts.remove(&cart.pos);
                    } else {
                        carts.entry(cart.pos).or_insert(cart);
                    }
                }
            }

            if carts.is_empty() {
                return Err(anyhow!("All carts are removed"));
            }

            if carts.len() == 1 {
                return carts
                    .into_keys()
                    .next()
                    .ok_or(anyhow!("Cannot find only cart left"));
            }
        }
    }

    enum Track {
        /// '|'
        Vertical,

        /// '-'
        Horizontal,

        /// '/'
        Slash,

        /// '\'
        Backslash,

        /// '+'
        Intersection,
    }

    enum Direction {
        Up,
        Right,
        Down,
        Left,
    }

    #[derive(Clone, Copy)]
    enum NextTurn {
        Left,
        Straight,
        Right,
    }

    struct Cart {
        pos: Pos,
        direction: Direction,
        next_turn: NextTurn,
    }

    impl Cart {
        fn traverse(&mut self, tracks: &HashMap<Pos, Track>) -> Result<()> {
            match self.direction {
                Direction::Up => {
                    // Find next pos.
                    if self.pos.1 == 0 {
                        return Err(anyhow!("y out of bounds"));
                    }
                    let next_pos = (self.pos.0, self.pos.1 - 1);

                    // Find next direction and next_turn.
                    let (next_direction, next_next_turn) = match tracks.get(&next_pos) {
                        Some(Track::Vertical) => (Direction::Up, self.next_turn),
                        Some(Track::Slash) => (Direction::Right, self.next_turn),
                        Some(Track::Backslash) => (Direction::Left, self.next_turn),
                        Some(Track::Intersection) => match self.next_turn {
                            NextTurn::Left => (Direction::Left, NextTurn::Straight),
                            NextTurn::Straight => (Direction::Up, NextTurn::Right),
                            NextTurn::Right => (Direction::Right, NextTurn::Left),
                        },
                        _ => return Err(anyhow!("Invalid track at: {:?}", next_pos)),
                    };

                    // Update cart.
                    self.pos = next_pos;
                    self.direction = next_direction;
                    self.next_turn = next_next_turn;
                }
                Direction::Right => {
                    let next_pos = (self.pos.0 + 1, self.pos.1);

                    let (next_direction, next_next_turn) = match tracks.get(&next_pos) {
                        Some(Track::Horizontal) => (Direction::Right, self.next_turn),
                        Some(Track::Slash) => (Direction::Up, self.next_turn),
                        Some(Track::Backslash) => (Direction::Down, self.next_turn),
                        Some(Track::Intersection) => match self.next_turn {
                            NextTurn::Left => (Direction::Up, NextTurn::Straight),
                            NextTurn::Straight => (Direction::Right, NextTurn::Right),
                            NextTurn::Right => (Direction::Down, NextTurn::Left),
                        },
                        _ => return Err(anyhow!("Invalid track at: {:?}", next_pos)),
                    };

                    self.pos = next_pos;
                    self.direction = next_direction;
                    self.next_turn = next_next_turn;
                }
                Direction::Down => {
                    let next_pos = (self.pos.0, self.pos.1 + 1);

                    let (next_direction, next_next_turn) = match tracks.get(&next_pos) {
                        Some(Track::Vertical) => (Direction::Down, self.next_turn),
                        Some(Track::Slash) => (Direction::Left, self.next_turn),
                        Some(Track::Backslash) => (Direction::Right, self.next_turn),
                        Some(Track::Intersection) => match self.next_turn {
                            NextTurn::Left => (Direction::Right, NextTurn::Straight),
                            NextTurn::Straight => (Direction::Down, NextTurn::Right),
                            NextTurn::Right => (Direction::Left, NextTurn::Left),
                        },
                        _ => return Err(anyhow!("Invalid track at: {:?}", next_pos)),
                    };

                    self.pos = next_pos;
                    self.direction = next_direction;
                    self.next_turn = next_next_turn;
                }
                Direction::Left => {
                    if self.pos.0 == 0 {
                        return Err(anyhow!("x out of bounds"));
                    }
                    let next_pos = (self.pos.0 - 1, self.pos.1);

                    let (next_direction, next_next_turn) = match tracks.get(&next_pos) {
                        Some(Track::Horizontal) => (Direction::Left, self.next_turn),
                        Some(Track::Slash) => (Direction::Down, self.next_turn),
                        Some(Track::Backslash) => (Direction::Up, self.next_turn),
                        Some(Track::Intersection) => match self.next_turn {
                            NextTurn::Left => (Direction::Down, NextTurn::Straight),
                            NextTurn::Straight => (Direction::Left, NextTurn::Right),
                            NextTurn::Right => (Direction::Up, NextTurn::Left),
                        },
                        _ => return Err(anyhow!("Invalid track at: {:?}", next_pos)),
                    };

                    self.pos = next_pos;
                    self.direction = next_direction;
                    self.next_turn = next_next_turn;
                }
            }

            Ok(())
        }
    }

    fn parse_input_into_carts_and_tracks(
        input: &str,
    ) -> Result<(BTreeMap<Pos, Cart>, HashMap<Pos, Track>)> {
        let mut carts = BTreeMap::new();
        let mut tracks = HashMap::new();

        for (y, line) in input.lines().enumerate() {
            for (x, ch) in line.trim_matches('@').char_indices() {
                let pos = (x, y);

                match ch {
                    '|' => {
                        tracks.entry(pos).or_insert(Track::Vertical);
                    }
                    '-' => {
                        tracks.entry(pos).or_insert(Track::Horizontal);
                    }
                    '/' => {
                        tracks.entry(pos).or_insert(Track::Slash);
                    }
                    '\\' => {
                        tracks.entry(pos).or_insert(Track::Backslash);
                    }
                    '+' => {
                        tracks.entry(pos).or_insert(Track::Intersection);
                    }
                    ' ' => {}
                    '^' => {
                        carts.entry(pos).or_insert(Cart {
                            pos,
                            direction: Direction::Up,
                            next_turn: NextTurn::Left,
                        });
                        tracks.entry(pos).or_insert(Track::Vertical);
                    }
                    '>' => {
                        carts.entry(pos).or_insert(Cart {
                            pos,
                            direction: Direction::Right,
                            next_turn: NextTurn::Left,
                        });
                        tracks.entry(pos).or_insert(Track::Horizontal);
                    }
                    'v' => {
                        carts.entry(pos).or_insert(Cart {
                            pos,
                            direction: Direction::Down,
                            next_turn: NextTurn::Left,
                        });
                        tracks.entry(pos).or_insert(Track::Vertical);
                    }
                    '<' => {
                        carts.entry(pos).or_insert(Cart {
                            pos,
                            direction: Direction::Left,
                            next_turn: NextTurn::Left,
                        });
                        tracks.entry(pos).or_insert(Track::Horizontal);
                    }
                    _ => return Err(anyhow!("Invalid track: {}", ch)),
                }
            }
        }

        Ok((carts, tracks))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            // '@'s workaround the editor's trim trailing whitespace feature.
            let input = r"@/->-\        @
@|   |  /----\@
@| /-+--+-\  |@
@| | |  | v  |@
@\-+-/  \-+--/@
@  \------/   @";

            assert_eq!(simulate_until_crash(input).unwrap(), (7, 3));
        }

        #[test]
        fn example_2() {
            let input = r"@/>-<\  @
@|   |  @
@| /<+-\@
@| | | v@
@\>+</ |@
@  |   ^@
@  \<->/@";

            assert_eq!(simulate_until_last_cart(input).unwrap(), (6, 4));
        }
    }
}
