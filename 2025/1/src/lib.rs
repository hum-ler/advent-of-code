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

    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let rotations = input
            .lines()
            .map(str::parse::<Rotation>)
            .collect::<Result<Vec<_>>>()?;

        let mut num = 50;
        let mut zeroes = 0;

        rotations.into_iter().for_each(|rotation| {
            num = rotation.apply(num);

            if num == 0 {
                zeroes += 1;
            }
        });

        Ok(zeroes)
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let rotations = input
            .lines()
            .map(str::parse::<Rotation>)
            .collect::<Result<Vec<_>>>()?;

        Ok(rotations
            .into_iter()
            .scan(50, |state, rotation| {
                let (num, zeroes) = rotation.apply_and_report_zeroes(*state);

                *state = num;

                Some(zeroes)
            })
            .sum())
    }

    enum Rotation {
        Left(u32),
        Right(u32),
    }

    impl FromStr for Rotation {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            if s.starts_with('L') {
                let Some(steps) = s.strip_prefix('L') else {
                    bail!("Cannot extract steps from input: {}", s);
                };

                if steps == "0" {
                    bail!("Invalid steps: 0");
                }

                let steps = steps.parse()?;

                Ok(Self::Left(steps))
            } else if s.starts_with('R') {
                let Some(steps) = s.strip_prefix('R') else {
                    bail!("Cannot extract steps from input: {}", s);
                };

                if steps == "0" {
                    bail!("Invalid steps: 0");
                }

                let steps = steps.parse()?;

                Ok(Self::Right(steps))
            } else {
                Err(anyhow!("Invalid instruction: {}", s))
            }
        }
    }

    impl Rotation {
        /// Applies the [Rotation] on the given num.
        ///
        /// Returns the next num.
        fn apply(&self, prev_num: u32) -> u32 {
            match self {
                Self::Left(steps) => (prev_num + 100 - steps % 100) % 100,
                Self::Right(steps) => (prev_num + steps) % 100,
            }
        }

        /// Applies the [Rotation] on the given num.
        ///
        /// Returns the next num and the num of times the dial passes 0. If the dial ends up
        /// pointing at 0, it will be included in the count.
        fn apply_and_report_zeroes(&self, prev_num: u32) -> (u32, u32) {
            match self {
                Self::Left(steps) => {
                    let next_num;
                    let mut zeroes = steps / 100;
                    let remainder = steps % 100;

                    if prev_num >= remainder {
                        next_num = prev_num - remainder;

                        // Add count if we stop at 0 exactly.
                        if next_num == 0 {
                            zeroes += 1;
                        }
                    } else {
                        // We will rotate pass 0, except when we start from 0.
                        if prev_num != 0 {
                            zeroes += 1;
                        }

                        next_num = 100 - (remainder - prev_num);
                    }

                    (next_num, zeroes)
                }
                Self::Right(steps) => {
                    let next_num = (prev_num + steps) % 100;
                    let zeroes = (prev_num + steps) / 100;

                    (next_num, zeroes)
                }
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"L68
L30
R48
L5
R60
L55
L1
L99
R14
L82";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 3);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 6);
        }
    }
}
