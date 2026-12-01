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

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let buttons = input
            .split_whitespace()
            .map(str::parse::<Button>)
            .collect::<Result<Vec<_>>>()?;

        let mut nums = HashSet::from([0]);
        let mut queue = VecDeque::from([(0, 0)]); // (button_presses_completed, curr_value)

        while let Some((button_presses, value)) = queue.pop_front() {
            if button_presses >= 3 {
                continue;
            }

            for button in &buttons {
                let output = button.apply(value)?;

                if nums.insert(output) && !queue.contains(&(button_presses + 1, output)) {
                    queue.push_back((button_presses + 1, output));
                }
            }
        }

        Ok(nums.into_iter().sum())
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let buttons = input
            .split_whitespace()
            .map(str::parse::<Button>)
            .collect::<Result<Vec<_>>>()?;

        let mut nums = HashSet::from([0]);
        let mut queue = VecDeque::from([0]);

        while let Some(value) = queue.pop_front() {
            for button in &buttons {
                let output = button.apply(value)?;

                if output < 10000 && nums.insert(output) && !queue.contains(&output) {
                    queue.push_back(output);
                }
            }
        }

        Ok(nums.into_iter().sum())
    }

    enum Button {
        Num(u32),
        Mul(u32),
        Div(u32),
        Replace(u32, u32),
        Oct,
        Bksp,
    }

    impl std::str::FromStr for Button {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some(face) = s.strip_prefix('[').and_then(|s| s.strip_suffix(']')) else {
                bail!("Invalid button: {}", s);
            };

            match face {
                "oct" => Ok(Self::Oct),
                "bksp" => Ok(Self::Bksp),
                s if s.starts_with('*') => {
                    let Some(num) = s.strip_prefix('*') else {
                        bail!("Cannot extract number from input: {}", s);
                    };

                    Ok(Self::Mul(num.parse()?))
                }
                s if s.starts_with('/') => {
                    let Some(num) = s.strip_prefix('/') else {
                        bail!("Cannot extract number from input: {}", s);
                    };

                    Ok(Self::Div(num.parse()?))
                }
                s if s.contains("->") => {
                    let Some((from, to)) = s.split_once("->") else {
                        bail!("Cannot split input into from and to: {}", s);
                    };

                    Ok(Self::Replace(from.parse()?, to.parse()?))
                }
                _ => Ok(Self::Num(face.parse()?)),
            }
        }
    }

    impl Button {
        fn apply(&self, value: u32) -> Result<u32> {
            match self {
                Self::Num(num) => Self::apply_num(*num, value),
                Self::Mul(num) => Self::apply_mul(*num, value),
                Self::Div(num) => Self::apply_div(*num, value),
                Self::Replace(from, to) => Self::apply_replace(*from, *to, value),
                Self::Oct => Self::apply_oct(value),
                Self::Bksp => Self::apply_bksp(value),
            }
        }

        fn apply_num(num: u32, value: u32) -> Result<u32> {
            if num > 9 {
                bail!("Only single-digit num is supported for now");
            }

            Ok(value * 10 + num)
        }

        fn apply_mul(num: u32, value: u32) -> Result<u32> {
            Ok(value * num)
        }

        fn apply_div(num: u32, value: u32) -> Result<u32> {
            Ok(value / num)
        }

        fn apply_replace(from: u32, to: u32, mut value: u32) -> Result<u32> {
            if from > 9 || to > 9 {
                bail!("Only single-digit from and to are supported for now");
            }

            let mut digits = Vec::new();

            if value == 0 {
                digits.push(0);
            } else {
                while value > 0 {
                    digits.push(value % 10);

                    value /= 10;
                }
            }

            digits.iter_mut().for_each(|digit| {
                if *digit == from {
                    *digit = to;
                }
            });

            digits
                .into_iter()
                .rev()
                .reduce(|acc, digit| acc * 10 + digit)
                .context("Cannot reduce digits")
        }

        fn apply_oct(value: u32) -> Result<u32> {
            let Some(highest_one) = value.highest_one() else {
                return Ok(0);
            };

            let mut offset = 0;
            let mut digits = Vec::new();

            while offset * 3 <= highest_one {
                digits.push((value >> (offset * 3)) & 7);

                offset += 1;
            }

            digits
                .into_iter()
                .rev()
                .reduce(|acc, digit| acc * 10 + digit)
                .context("Cannot reduce digits")
        }

        fn apply_bksp(value: u32) -> Result<u32> {
            Ok(value / 10)
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        #[test]
        fn test_1_a() {
            assert_eq!(Button::Num(3).apply(0).unwrap(), 3);
            assert_eq!(Button::Num(3).apply(3).unwrap(), 33);
        }

        #[test]
        fn test_1_b() {
            assert_eq!(Button::Mul(11).apply(0).unwrap(), 0);
            assert_eq!(Button::Mul(11).apply(123).unwrap(), 1353);
        }

        #[test]
        fn test_1_c() {
            assert_eq!(Button::Div(7).apply(118).unwrap(), 16);
            assert_eq!(Button::Div(7).apply(16).unwrap(), 2);
        }

        #[test]
        fn test_1_d() {
            assert_eq!(Button::Replace(1, 8).apply(101).unwrap(), 808);
            assert_eq!(Button::Replace(0, 8).apply(0).unwrap(), 8);
        }

        #[test]
        fn test_1_e() {
            assert_eq!(Button::Oct.apply(123).unwrap(), 173);
            assert_eq!(Button::Oct.apply(173).unwrap(), 255);
        }

        #[test]
        fn test_1_f() {
            assert_eq!(Button::Bksp.apply(26).unwrap(), 2);
            assert_eq!(Button::Bksp.apply(2).unwrap(), 0);
            assert_eq!(Button::Bksp.apply(0).unwrap(), 0);
        }

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 4268);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 35332647);
        }
    }
}
