use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::ops::{Mul, Rem};

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        // See https://en.wikipedia.org/wiki/Linear_congruential_generator.

        let (a_start, b_start) = parse_input_into_start_values(input)?;

        simple_generator_matches(a_start, b_start, 40000000)
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let (a_start, b_start) = parse_input_into_start_values(input)?;

        picky_generator_matches(a_start, b_start, 5000000)
    }

    struct SimpleGenerator<T> {
        factor: T,
        modulus: T,
        value: T,
    }

    impl<T> Iterator for SimpleGenerator<T>
    where
        T: Mul<Output = T> + Rem<Output = T> + Copy,
    {
        type Item = T;

        fn next(&mut self) -> Option<Self::Item> {
            self.value = (self.value * self.factor) % self.modulus;

            Some(self.value)
        }
    }

    struct PickyGenerator<T> {
        factor: T,
        modulus: T,
        value: T,
        value_is_multiple_of: T,
    }

    impl<T> Iterator for PickyGenerator<T>
    where
        T: Mul<Output = T> + Rem<Output = T> + Copy + IsMultipleOf,
    {
        type Item = T;

        fn next(&mut self) -> Option<Self::Item> {
            loop {
                self.value = (self.value * self.factor) % self.modulus;

                if self.value.is_multiple_of(self.value_is_multiple_of) {
                    break;
                }
            }

            Some(self.value)
        }
    }

    trait IsMultipleOf {
        #[allow(clippy::wrong_self_convention)]
        fn is_multiple_of(self, rhs: Self) -> bool;
    }

    impl IsMultipleOf for u64 {
        fn is_multiple_of(self, rhs: Self) -> bool {
            // This only works because is_multiple_of is an u64 inherent function, which has
            // precedence. Otherwise, there would be a recursive loop.
            //
            // We can also disambiguate by using <u64>::is_multiple_of(self, rhs).
            self.is_multiple_of(rhs)
        }
    }

    fn parse_input_into_start_values(input: &str) -> Result<(u64, u64)> {
        let mut a_start = None;
        let mut b_start = None;

        for line in input.lines() {
            if line.starts_with("Generator A starts with ") {
                a_start = line.strip_prefix("Generator A starts with ");
            } else if line.starts_with("Generator B starts with ") {
                b_start = line.strip_prefix("Generator B starts with ");
            } else {
                return Err(anyhow!("Invalid input: {}", line));
            }
        }

        let Some(a_start) = a_start else {
            return Err(anyhow!("Cannot get start value for generator A"));
        };
        let Some(b_start) = b_start else {
            return Err(anyhow!("Cannot get start value for generator B"));
        };

        let a_start_value = a_start.parse()?;
        let b_start_value = b_start.parse()?;

        Ok((a_start_value, b_start_value))
    }

    fn simple_generator_matches(a_start: u64, b_start: u64, cycles: usize) -> Result<usize> {
        let a = SimpleGenerator {
            factor: 16807,
            modulus: 2147483647,
            value: a_start,
        };
        let b = SimpleGenerator {
            factor: 48271,
            modulus: 2147483647,
            value: b_start,
        };

        Ok(a.zip(b)
            .take(cycles)
            .filter(|(a, b)| a & 0xffff == b & 0xffff)
            .count())
    }

    fn picky_generator_matches(a_start: u64, b_start: u64, cycles: usize) -> Result<usize> {
        let a = PickyGenerator {
            factor: 16807,
            modulus: 2147483647,
            value: a_start,
            value_is_multiple_of: 4,
        };
        let b = PickyGenerator {
            factor: 48271,
            modulus: 2147483647,
            value: b_start,
            value_is_multiple_of: 8,
        };

        Ok(a.zip(b)
            .take(cycles)
            .filter(|(a, b)| a & 0xffff == b & 0xffff)
            .count())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(simple_generator_matches(65, 8921, 40000000).unwrap(), 588);
        }

        #[test]
        fn example_2() {
            assert_eq!(picky_generator_matches(65, 8921, 5000000).unwrap(), 309);
        }
    }
}
