use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Result, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        // See https://en.wikipedia.org/wiki/Chinese_remainder_theorem.
        //
        // By inspection of the input, all the disc positions are pairwise coprime.

        let discs = input
            .lines()
            .map(str::parse::<Disc>)
            .collect::<Result<Vec<_>>>()?;

        // We are solving for all disc_i:
        //    t + a_i === 0    (mod n_i)
        // => t       === -a_i (mod n_i)
        // where:
        // - t is the shortest time we are solving for;
        // - a_i is the cycle offset for disc_i, i.e. disc_i.time_to_reach_disc +
        //   disc_i.pos_at_time_0;
        // - n_i is disc_i's cycle len, i.e. disc_i.positions.

        let congruences = discs
            .into_iter()
            .map(|disc| {
                // Convert -a to positive equivalent (mod n).
                let mut a: i32 = -((disc.time_to_reach_disc + disc.pos_at_time_0) as i32);
                while a < 0 {
                    a += disc.positions as i32;
                }

                (a as u32, disc.positions)
            })
            .collect::<Vec<_>>();

        Ok(chinese_remainder_theorem(&congruences))
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let mut discs = input
            .lines()
            .map(str::parse::<Disc>)
            .collect::<Result<Vec<_>>>()?;
        discs.push(Disc {
            positions: 11,
            pos_at_time_0: 0,
            time_to_reach_disc: discs.len() as u32 + 1,
        });

        let congruences = discs
            .into_iter()
            .map(|disc| {
                // Convert -a to positive equivalent (mod n).
                let mut a: i32 = -((disc.time_to_reach_disc + disc.pos_at_time_0) as i32);
                while a < 0 {
                    a += disc.positions as i32;
                }

                (a as u32, disc.positions)
            })
            .collect::<Vec<_>>();

        Ok(chinese_remainder_theorem(&congruences))
    }

    struct Disc {
        /// Number of positions that the [Disc] can take.
        positions: u32,

        /// Index into [Disc::positions] when time = 0.
        pos_at_time_0: u32,

        /// The time for the capsule to reach this [Disc] after pressing the button when time = 0.
        ///
        /// This is equal to the Disc number.
        time_to_reach_disc: u32,
    }

    impl std::str::FromStr for Disc {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((time_to_reach_disc, pos)) = s
                .strip_prefix("Disc #")
                .and_then(|s| s.strip_suffix('.'))
                .and_then(|s| s.split_once(" has "))
            else {
                bail!(
                    "Cannot split input into time to reach disc and positions: {}",
                    s
                );
            };

            let Some((positions, pos_at_time_0)) =
                pos.split_once(" positions; at time=0, it is at position ")
            else {
                bail!(
                    "Cannot split input into positions and position at time 0: {}",
                    pos
                );
            };

            let positions = positions.parse()?;
            let pos_at_time_0 = pos_at_time_0.parse()?;
            let time_to_reach_disc = time_to_reach_disc.parse()?;

            Ok(Self {
                positions,
                pos_at_time_0,
                time_to_reach_disc,
            })
        }
    }

    /// Solves a system of congruences using Chinese remainder theorem.
    ///
    /// [(a, n)]
    fn chinese_remainder_theorem(congruences: &[(u32, u32)]) -> u32 {
        let moduli_product = congruences.iter().map(|t| t.1).product::<u32>();

        congruences
            .iter()
            .map(|(a, modulus)| {
                let n = moduli_product / modulus;
                let m = modular_inverse(n, *modulus);

                a * m * n
            })
            .sum::<u32>()
            % moduli_product
    }

    /// Finds the multiplicative inverse of a (mod n).
    ///
    /// Solves a * i === 1 (mod n).
    fn modular_inverse(a: u32, modulus: u32) -> u32 {
        for inverse in 0..modulus {
            if (a * inverse) % modulus == 1 {
                return inverse;
            }
        }

        unreachable!()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"Disc #1 has 5 positions; at time=0, it is at position 4.
Disc #2 has 2 positions; at time=0, it is at position 1.";

            assert_eq!(part_1(input).unwrap(), 5);
        }
    }
}
