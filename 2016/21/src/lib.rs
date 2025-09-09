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

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<String> {
        scramble("abcdefgh", input)
    }

    pub(super) fn part_2(input: &str) -> Result<String> {
        unscramble("fbgdceah", input)
    }

    enum Op {
        SwapPos(usize, usize),
        SwapLetter(char, char),
        RotateLeft(usize),
        RotateRight(usize),
        RotateLetterPos(char),
        RevPos(usize, usize),
        MovePos(usize, usize),
    }

    impl FromStr for Op {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            if s.starts_with("swap position ") {
                let Some((x, y)) = s
                    .strip_prefix("swap position ")
                    .and_then(|s| s.split_once(" with position "))
                else {
                    return Err(anyhow!("Cannot split input into x and y: {}", s));
                };

                let x = x.parse()?;
                let y = y.parse()?;

                Ok(Self::SwapPos(x, y))
            } else if s.starts_with("swap letter ") {
                let Some((x, y)) = s
                    .strip_prefix("swap letter ")
                    .and_then(|s| s.split_once(" with letter "))
                else {
                    return Err(anyhow!("Cannot split input into x and y: {}", s));
                };

                let Some(x) = x.chars().next() else {
                    return Err(anyhow!("Cannot extract x from input: {}", x));
                };
                let Some(y) = y.chars().next() else {
                    return Err(anyhow!("Cannot extract y from input: {}", y));
                };

                Ok(Self::SwapLetter(x, y))
            } else if s.starts_with("rotate left ") {
                let Some(steps) = s
                    .strip_prefix("rotate left ")
                    .and_then(|s| s.trim_end_matches('s').strip_suffix(" step"))
                else {
                    return Err(anyhow!("Cannot extract steps from input: {}", s));
                };

                let steps = steps.parse()?;

                Ok(Self::RotateLeft(steps))
            } else if s.starts_with("rotate right ") {
                let Some(steps) = s
                    .strip_prefix("rotate right ")
                    .and_then(|s| s.trim_end_matches('s').strip_suffix(" step"))
                else {
                    return Err(anyhow!("Cannot extract steps from input: {}", s));
                };

                let steps = steps.parse()?;

                Ok(Self::RotateRight(steps))
            } else if s.starts_with("rotate based on position of letter ") {
                let Some(letter) = s.strip_prefix("rotate based on position of letter ") else {
                    return Err(anyhow!("Cannot extract letter from input: {}", s));
                };

                let Some(letter) = letter.chars().next() else {
                    return Err(anyhow!("Cannot extract letter from input: {}", letter));
                };

                Ok(Self::RotateLetterPos(letter))
            } else if s.starts_with("reverse positions ") {
                let Some((x, y)) = s
                    .strip_prefix("reverse positions ")
                    .and_then(|s| s.split_once(" through "))
                else {
                    return Err(anyhow!("Cannot split input into x and y: {}", s));
                };

                let x = x.parse()?;
                let y = y.parse()?;

                if x > y {
                    return Err(anyhow!("Cannot rev from {} through {} (x > y)", x, y));
                }

                Ok(Self::RevPos(x, y))
            } else if s.starts_with("move position ") {
                let Some((x, y)) = s
                    .strip_prefix("move position ")
                    .and_then(|s| s.split_once(" to position "))
                else {
                    return Err(anyhow!("Cannot split input into x and y: {}", s));
                };

                let x = x.parse()?;
                let y = y.parse()?;

                Ok(Self::MovePos(x, y))
            } else {
                Err(anyhow!("Invalid op: {}", s))
            }
        }
    }

    impl Op {
        fn exec(&self, password: Vec<char>) -> Result<Vec<char>> {
            match self {
                Self::SwapPos(x, y) => Self::swap_pos(x, y, password),
                Self::SwapLetter(x, y) => Self::swap_letter(x, y, password),
                Self::RotateLeft(steps) => Self::rotate_left(steps, password),
                Self::RotateRight(steps) => Self::rotate_right(steps, password),
                Self::RotateLetterPos(letter) => Self::rotate_letter_pos(letter, password),
                Self::RevPos(x, y) => Self::rev_pos(x, y, password),
                Self::MovePos(x, y) => Self::move_pos(x, y, password),
            }
        }

        fn swap_pos(x: &usize, y: &usize, mut password: Vec<char>) -> Result<Vec<char>> {
            password.swap(*x, *y);

            Ok(password)
        }

        fn swap_letter(x: &char, y: &char, mut password: Vec<char>) -> Result<Vec<char>> {
            let Some(x) = password.iter().position(|ch| ch == x) else {
                return Err(anyhow!("Cannot find pos of x: {}", x));
            };
            let Some(y) = password.iter().position(|ch| ch == y) else {
                return Err(anyhow!("Cannot find pos of y: {}", y));
            };

            password.swap(x, y);

            Ok(password)
        }

        fn rotate_left(steps: &usize, mut password: Vec<char>) -> Result<Vec<char>> {
            let steps = *steps % password.len();
            password.rotate_left(steps);

            Ok(password)
        }

        fn rotate_right(steps: &usize, mut password: Vec<char>) -> Result<Vec<char>> {
            let steps = *steps % password.len();
            password.rotate_right(steps);

            Ok(password)
        }

        fn rotate_letter_pos(letter: &char, mut password: Vec<char>) -> Result<Vec<char>> {
            let Some(pos) = password.iter().position(|ch| ch == letter) else {
                return Err(anyhow!("Cannot find pos of letter: {}", letter));
            };

            let len = password.len();
            match pos {
                0..4 => password.rotate_right((1 + pos) % len),
                4.. => password.rotate_right((2 + pos) % len),
            }

            Ok(password)
        }

        fn rev_pos(x: &usize, y: &usize, mut password: Vec<char>) -> Result<Vec<char>> {
            if x > y {
                return Err(anyhow!("Cannot rev from {} through {} (x > y)", x, y));
            }

            let reverse = password[*x..=*y].iter().rev().copied().collect::<Vec<_>>();
            password[*x..=*y].copy_from_slice(&reverse);

            Ok(password)
        }

        fn move_pos(x: &usize, y: &usize, mut password: Vec<char>) -> Result<Vec<char>> {
            if x == y {
                return Ok(password);
            }

            let x = password.remove(*x);
            password.insert(*y, x);

            Ok(password)
        }

        /// Reverts the effect of [Op::exec].
        fn undo(&self, password: Vec<char>) -> Result<Vec<char>> {
            match self {
                Self::SwapPos(x, y) => Self::swap_pos(x, y, password),
                Self::SwapLetter(x, y) => Self::swap_letter(x, y, password),
                Self::RotateLeft(steps) => Self::rotate_right(steps, password),
                Self::RotateRight(steps) => Self::rotate_left(steps, password),
                Self::RotateLetterPos(letter) => Self::undo_rotate_letter_pos(letter, password),
                Self::RevPos(x, y) => Self::rev_pos(x, y, password),
                Self::MovePos(x, y) => Self::move_pos(y, x, password),
            }
        }

        /// Reverts the effect of [Op::rotate_letter_pos].
        fn undo_rotate_letter_pos(letter: &char, mut password: Vec<char>) -> Result<Vec<char>> {
            let Some(curr_pos) = password.iter().position(|ch| ch == letter) else {
                return Err(anyhow!("Cannot find curr pos of letter: {}", letter));
            };

            let len = password.len();
            let mut prev_pos = None;
            for pos in 0..len {
                if (pos < 4 && (2 * pos + 1) % len == curr_pos)
                    || (pos >= 4 && (2 * pos + 2) % len == curr_pos)
                {
                    prev_pos = Some(pos);

                    break;
                }
            }
            let Some(prev_pos) = prev_pos else {
                return Err(anyhow!("Cannot find prev pos of letter: {}", letter));
            };

            if prev_pos < curr_pos {
                password.rotate_left(curr_pos - prev_pos);
            } else {
                password.rotate_right(prev_pos - curr_pos);
            }

            Ok(password)
        }
    }

    fn scramble(password: &str, ops: &str) -> Result<String> {
        let password = password.chars().collect::<Vec<_>>();
        let ops = ops
            .lines()
            .map(str::parse::<Op>)
            .collect::<Result<Vec<_>>>()?;

        Ok(ops
            .iter()
            .try_fold(password, |acc, op| op.exec(acc))?
            .into_iter()
            .collect())
    }

    fn unscramble(password: &str, ops: &str) -> Result<String> {
        let password = password.chars().collect::<Vec<_>>();
        let ops = ops
            .lines()
            .map(str::parse::<Op>)
            .collect::<Result<Vec<_>>>()?;

        Ok(ops
            .iter()
            .rev()
            .try_fold(password, |acc, op| op.undo(acc))?
            .into_iter()
            .collect())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let ops = r"swap position 4 with position 0
swap letter d with letter b
reverse positions 0 through 4
rotate left 1 step
move position 1 to position 4
move position 3 to position 0
rotate based on position of letter b
rotate based on position of letter d";

            assert_eq!(scramble("abcde", ops).unwrap(), "decab");
        }
    }
}
