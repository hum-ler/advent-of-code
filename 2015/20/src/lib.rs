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
        let threshold = input.parse()?;

        for i in 1.. {
            if presents_10_per_elf(i)? >= threshold {
                return Ok(i);
            }
        }

        unreachable!()
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let threshold = input.parse()?;

        for i in 1.. {
            if presents_11_per_elf(i)? >= threshold {
                return Ok(i);
            }
        }

        unreachable!()
    }

    /// Calculates the number of presents received by the given house.
    ///
    /// Each Elf delivers 10 * elf_number presents.
    fn presents_10_per_elf(house: u32) -> Result<u32> {
        if house == 0 {
            bail!("Invalid house number: 0");
        }

        if house == 1 {
            return Ok(10);
        }

        let sum_of_elves = (2..=house.isqrt()).fold(1 + house, |acc, i| {
            if house.is_multiple_of(i) {
                // Divisible by i.
                if house / i == i {
                    // Exact sq root.
                    acc + i
                } else {
                    acc + i + house / i
                }
            } else {
                acc
            }
        });

        Ok(sum_of_elves * 10)
    }

    /// Calculates the number of presents received by the given house.
    ///
    /// Each Elf delivers 11 * elf_number presents to first 50 houses.
    fn presents_11_per_elf(house: u32) -> Result<u32> {
        if house == 0 {
            bail!("Invalid house number: 0");
        }

        let sum_of_elves = (1..=house.isqrt()).fold(0, |mut acc, i| {
            if house.is_multiple_of(i) {
                if house / i <= 50 {
                    acc += i;
                }

                //    house / (house / i) <= 50
                // =>                   i <= 50
                if i <= 50 {
                    acc += house / i;
                }
            }

            acc
        });

        Ok(sum_of_elves * 11)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(presents_10_per_elf(1).unwrap(), 10);
            assert_eq!(presents_10_per_elf(4).unwrap(), 70);
        }
    }
}
