use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<String> {
        let mut keypad = SquareKeypad::new();

        input
            .lines()
            .map(|line| {
                keypad.follow_instructions(line)?;
                keypad
                    .curr_button()
                    .ok_or(anyhow!("Cannot get current button"))
            })
            .collect()
    }

    pub(super) fn part_2(input: &str) -> Result<String> {
        let mut keypad = DiamondKeypad::new();

        input
            .lines()
            .map(|line| {
                keypad.follow_instructions(line)?;
                keypad
                    .curr_button()
                    .ok_or(anyhow!("Cannot get current button"))
            })
            .collect()
    }

    /// (row, col)
    type Pos = (usize, usize);

    trait Keypad {
        /// Creates a new [Keypad], initialising curr button as '5'.
        fn new() -> Self;

        /// Processes a string of instructions ('U', 'R', 'D', 'L').
        fn follow_instructions(&mut self, instructions: &str) -> Result<()>;

        /// Gets the curr button on the [Keypad].
        fn curr_button(&self) -> Option<char>;
    }

    struct SquareKeypad {
        pos: Pos,
    }

    impl Keypad for SquareKeypad {
        fn new() -> Self {
            // Init to '5'.
            Self { pos: (1, 1) }
        }

        fn follow_instructions(&mut self, instructions: &str) -> Result<()> {
            instructions.chars().try_for_each(|direction| {
                match direction {
                    'U' if self.pos.0 > 0 => self.pos = (self.pos.0 - 1, self.pos.1),
                    'R' if self.pos.1 < 2 => self.pos = (self.pos.0, self.pos.1 + 1),
                    'D' if self.pos.0 < 2 => self.pos = (self.pos.0 + 1, self.pos.1),
                    'L' if self.pos.1 > 0 => self.pos = (self.pos.0, self.pos.1 - 1),
                    'U' | 'R' | 'D' | 'L' => {}
                    _ => return Err(anyhow!("Invalid direction: {}", direction)),
                }

                Ok(())
            })
        }

        fn curr_button(&self) -> Option<char> {
            match self.pos {
                (0, 0) => Some('1'),
                (0, 1) => Some('2'),
                (0, 2) => Some('3'),
                (1, 0) => Some('4'),
                (1, 1) => Some('5'),
                (1, 2) => Some('6'),
                (2, 0) => Some('7'),
                (2, 1) => Some('8'),
                (2, 2) => Some('9'),
                _ => None,
            }
        }
    }

    struct DiamondKeypad {
        pos: Pos,
    }

    impl Keypad for DiamondKeypad {
        fn new() -> Self {
            // Init to '5'.
            Self { pos: (2, 0) }
        }

        fn follow_instructions(&mut self, instructions: &str) -> Result<()> {
            instructions.chars().try_for_each(|direction| {
                match (direction, self.pos.0, self.pos.1) {
                    ('U', 2.., 1 | 3) | ('U', 1.., 2) => self.pos = (self.pos.0 - 1, self.pos.1),
                    ('R', 1 | 3, ..3) | ('R', 2, ..4) => self.pos = (self.pos.0, self.pos.1 + 1),
                    ('D', ..3, 1 | 3) | ('D', ..4, 2) => self.pos = (self.pos.0 + 1, self.pos.1),
                    ('L', 1 | 3, 2..) | ('L', 2, 1..) => self.pos = (self.pos.0, self.pos.1 - 1),
                    ('U', _, _) | ('R', _, _) | ('D', _, _) | ('L', _, _) => {}
                    _ => return Err(anyhow!("Invalid direction: {}", direction)),
                }

                Ok(())
            })
        }

        fn curr_button(&self) -> Option<char> {
            match self.pos {
                (0, 2) => Some('1'),
                (1, 1) => Some('2'),
                (1, 2) => Some('3'),
                (1, 3) => Some('4'),
                (2, 0) => Some('5'),
                (2, 1) => Some('6'),
                (2, 2) => Some('7'),
                (2, 3) => Some('8'),
                (2, 4) => Some('9'),
                (3, 1) => Some('A'),
                (3, 2) => Some('B'),
                (3, 3) => Some('C'),
                (4, 2) => Some('D'),
                _ => None,
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"ULL
RRDDD
LURDL
UUUUD";

            assert_eq!(part_1(input).unwrap(), "1985");
        }

        #[test]
        fn example_2() {
            let input = r"ULL
RRDDD
LURDL
UUUUD";

            assert_eq!(part_2(input).unwrap(), "5DB3");
        }
    }
}
