use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{
        collections::{HashSet, VecDeque},
        iter,
    };

    use anyhow::{Result, bail};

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
                let output = button.apply(value);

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
                let output = button.apply(value);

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

                    let num = num.parse()?;
                    if num > 9 {
                        bail!("Only single-digit num is supported: {}", s);
                    }

                    Ok(Self::Mul(num))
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

                    let from = from.parse()?;
                    let to = to.parse()?;
                    if from > 9 || to > 9 {
                        bail!("Only single-digit replacement is supported: {}", s);
                    }

                    Ok(Self::Replace(from, to))
                }
                _ => Ok(Self::Num(face.parse()?)),
            }
        }
    }

    impl Button {
        fn apply(&self, value: u32) -> u32 {
            match self {
                Self::Num(num) => Self::apply_num(*num, value),
                Self::Mul(num) => Self::apply_mul(*num, value),
                Self::Div(num) => Self::apply_div(*num, value),
                Self::Replace(from, to) => Self::apply_replace(*from, *to, value),
                Self::Oct => Self::apply_oct(value),
                Self::Bksp => Self::apply_bksp(value),
            }
        }

        fn apply_num(num: u32, value: u32) -> u32 {
            value * 10 + num
        }

        fn apply_mul(num: u32, value: u32) -> u32 {
            value * num
        }

        fn apply_div(num: u32, value: u32) -> u32 {
            value / num
        }

        fn apply_replace(from: u32, to: u32, value: u32) -> u32 {
            let rev_digits = iter::successors(Some(value), |d| (*d > 9).then_some(d / 10))
                .map(|d| d % 10)
                .collect::<Vec<_>>();

            rev_digits
                .into_iter()
                .rev()
                .map(|digit| if digit == from { to } else { digit })
                .fold(0, |acc, digit| acc * 10 + digit)
        }

        fn apply_oct(value: u32) -> u32 {
            let rev_digits = iter::successors(Some(value), |d| (*d > 7).then_some(d >> 3))
                .map(|d| d & 7)
                .collect::<Vec<_>>();

            rev_digits
                .into_iter()
                .rev()
                .fold(0, |acc, digit| acc * 10 + digit)
        }

        fn apply_bksp(value: u32) -> u32 {
            value / 10
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        #[test]
        fn test_1_a() {
            assert_eq!(Button::Num(3).apply(0), 3);
            assert_eq!(Button::Num(3).apply(3), 33);
        }

        #[test]
        fn test_1_b() {
            assert_eq!(Button::Mul(11).apply(0), 0);
            assert_eq!(Button::Mul(11).apply(123), 1353);
        }

        #[test]
        fn test_1_c() {
            assert_eq!(Button::Div(7).apply(118), 16);
            assert_eq!(Button::Div(7).apply(16), 2);
        }

        #[test]
        fn test_1_d() {
            assert_eq!(Button::Replace(1, 8).apply(101), 808);
            assert_eq!(Button::Replace(0, 8).apply(0), 8);
        }

        #[test]
        fn test_1_e() {
            assert_eq!(Button::Oct.apply(123), 173);
            assert_eq!(Button::Oct.apply(173), 255);
        }

        #[test]
        fn test_1_f() {
            assert_eq!(Button::Bksp.apply(26), 2);
            assert_eq!(Button::Bksp.apply(2), 0);
            assert_eq!(Button::Bksp.apply(0), 0);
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
