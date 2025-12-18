use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{iter, str::FromStr};

    use anyhow::{Context, Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let mut cups = input.parse::<Cups>()?;

        cups.simulate_moves(100);

        cups.seq_from_cup_1()
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let mut cups = input.parse::<Cups>()?.resize(1000000)?;

        cups.simulate_moves(10000000);

        Ok(cups.seq(1, 3).into_iter().skip(1).product())
    }

    struct Cups {
        /// Simulated linked list (index is 1-based, next_cup[0] is unused).
        ///
        /// [cup -> next_cup]
        next_cup: Vec<usize>,

        /// Index to the current cup (1-based).
        current_cup: usize,

        /// Total num of cups.
        total_cups: usize,
    }

    impl FromStr for Cups {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            if !s.is_ascii() {
                bail!("Invalid input (not ASCII): {}", s);
            }

            let cups = s
                .chars()
                .map(|ch| {
                    if ch.is_ascii_digit() {
                        ch.to_digit(10).context("Cannot convert char to digit")
                    } else {
                        Err(anyhow!("Invalid input: {}", ch))
                    }
                })
                .collect::<Result<Vec<_>>>()?;
            if !Self::is_valid_cups_seq(&cups) {
                bail!(
                    "Invalid cups (must be a rearranged seq from 1 up to 9): {:?}",
                    cups
                );
            }

            let next_cup = Self::convert_cups_to_next_cup(&cups);

            let current_cup = cups
                .first()
                .map(|d| *d as usize)
                .context("Cannot extract current cup")?;

            let total_cups = cups.len();

            Ok(Self {
                next_cup,
                current_cup,
                total_cups,
            })
        }
    }

    impl Cups {
        /// Increases the size of [Cups] to the new given total num of cups. Existing cups will be
        /// retained.
        ///
        /// total_cups must be >= existing size.
        fn resize(self, total_cups: usize) -> Result<Self> {
            if total_cups < self.total_cups {
                bail!("existing cups will be truncated");
            }

            if total_cups == self.total_cups {
                return Ok(self);
            }

            // Init the new Vec by linking each cup -> cup + 1.
            let mut next_cup = (1..=total_cups + 1).collect::<Vec<_>>();

            // Copy over the data from the prior next_cup.
            for (cup, prior_next_cup) in self.next_cup.into_iter().enumerate() {
                next_cup[cup] = if prior_next_cup == self.current_cup {
                    // Link to an entirely new cup instead of looping back to current_cup.
                    self.total_cups + 1
                } else {
                    prior_next_cup
                }
            }

            // The last cup should loop back to current_cup.
            next_cup[total_cups] = self.current_cup;

            Ok(Self {
                next_cup,
                total_cups,
                ..self
            })
        }

        fn simulate_moves(&mut self, moves: usize) {
            let wrapping_sub = |cup: usize| {
                if cup == 1 { self.total_cups } else { cup - 1 }
            };

            for _ in 0..moves {
                let pickup_1 = self.next_cup[self.current_cup];
                let pickup_2 = self.next_cup[pickup_1];
                let pickup_3 = self.next_cup[pickup_2];
                let next_current_cup = self.next_cup[pickup_3];

                let mut dropoff = wrapping_sub(self.current_cup);
                while dropoff == pickup_1 || dropoff == pickup_2 || dropoff == pickup_3 {
                    dropoff = wrapping_sub(dropoff);
                }

                self.next_cup[self.current_cup] = next_current_cup;
                self.next_cup[pickup_3] = self.next_cup[dropoff];
                self.next_cup[dropoff] = pickup_1;
                self.current_cup = next_current_cup;
            }
        }

        // Retrieves the seq of the desired len, beginning from the given cup.
        //
        // The first element of the output, if len > 0, is always from_cup.
        fn seq(&self, from_cup: usize, len: usize) -> Vec<usize> {
            iter::successors(Some(from_cup), |cup| Some(self.next_cup[*cup]))
                .take(len)
                .collect()
        }

        /// Helper fn that generates the output for part 1.
        fn seq_from_cup_1(&self) -> Result<u32> {
            if self.next_cup.len() > 10 {
                bail!("Cups must range from 1..=9");
            }

            self.seq(1, self.next_cup.len() - 1)
                .into_iter()
                .skip(1)
                .try_fold(0, |acc, cup| {
                    if cup < 10 {
                        Ok(acc * 10 + cup as u32)
                    } else {
                        Err(anyhow!("Invalid cup (must be 1..=9): {}", cup))
                    }
                })
        }

        fn is_valid_cups_seq(cups: &[u32]) -> bool {
            // Contains 1 to 9 cups.
            if cups.is_empty() || cups.len() > 9 {
                return false;
            }

            let mut cups = cups.to_vec();
            cups.sort_unstable();

            // Seq must start from 1.
            if !cups[0] == 1 {
                return false;
            }

            // Every cup must be 1 apart.
            cups.windows(2)
                .all(|window| window[0].abs_diff(window[1]) == 1)
        }

        fn convert_cups_to_next_cup(cups: &[u32]) -> Vec<usize> {
            let mut next_cup = vec![0; cups.len() + 1];

            // cup -> next_cup
            for window in cups.windows(2) {
                next_cup[window[0] as usize] = window[1] as usize;
            }

            // last_cup -> first_cup
            next_cup[cups[cups.len() - 1] as usize] = cups[0] as usize;

            next_cup
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let mut cups = "389125467".parse::<Cups>().unwrap();
            cups.simulate_moves(10);
            assert_eq!(cups.seq_from_cup_1().unwrap(), 92658374);

            let mut cups = "389125467".parse::<Cups>().unwrap();
            cups.simulate_moves(100);
            assert_eq!(cups.seq_from_cup_1().unwrap(), 67384529);
        }

        #[test]
        fn example_2() {
            let mut cups = "389125467"
                .parse::<Cups>()
                .unwrap()
                .resize(1000000)
                .unwrap();

            cups.simulate_moves(10000000);

            assert_eq!(cups.seq(1, 3), [1, 934001, 159792]);
        }
    }
}
