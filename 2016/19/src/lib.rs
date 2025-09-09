use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::Result;

    pub(super) fn part_1(input: &str) -> Result<u32> {
        // See https://en.wikipedia.org/wiki/Josephus_problem.

        let n = input.parse()?;

        Ok(josephus_2(n))
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        // n and k are both shrinking per iteration: n by 1, k by half the rate, so 1 or 0.
        //
        // Brute-forcing the solution takes under 3 min, but once we have the naive solution, we can
        // run some numbers to look for the trend:
        //         n |  1  2  3  4  5  6  7  8  9 10 11 12 13 14 15 16 17 18 19 20
        // ----------|-------------------------------------------------------------
        //  survivor |  1  1  3  1  2  3  5  7  9  1  2  3  4  5  6  7  8  9 11 13
        //
        //         n | 21 22 23 24 25 26 27 28 29 30 31 32 33 34 35 36 37 38 39 40
        // ----------|-------------------------------------------------------------
        //  survivor | 15 17 19 21 23 25 27  1  2  3  4  5  6  7  8  9 10 11 12 13
        //
        //         n | 41 42 43 44 45 46 47 48 49 50 51 52 53 54 55 56 57 58 59 60
        // ----------|-------------------------------------------------------------
        //  survivor | 14 15 16 17 18 19 20 21 22 23 24 25 26 27 29 31 33 35 37 39
        //
        // Observations:
        //  (i) if n is a power of 3, survivor = n;
        // (ii) after n (the power of 3), survivor runs from 1 to n, and then followed by skipping n
        //      even numbers until the next power of 3.

        let n = input.parse()?;

        Ok(shrinking_circle(n))
    }

    /// Finds the 1-based survivor of the Josephus problem where k = 2.
    fn josephus_2(n: u32) -> u32 {
        // Formula: 2 * (n - n.highest_one_bit()) - 1
        ((n & !n.highest_one_bit()) << 1) | 1
    }

    trait Unsigned {
        fn highest_one_bit(self) -> Self;
    }

    impl Unsigned for u32 {
        fn highest_one_bit(self) -> Self {
            if self.is_power_of_two() {
                self
            } else {
                self.next_power_of_two() >> 1
            }
        }
    }

    /// Finds the 1-based survivor of a modified Josephus problem with a decreasing n and k = n / 2.
    fn shrinking_circle(n: u32) -> u32 {
        let mut next_exp = 0;
        let mut next_power_of_3;
        loop {
            next_power_of_3 = 3u32.pow(next_exp);

            if n == next_power_of_3 {
                return n;
            }

            if n < next_power_of_3 {
                break;
            }

            next_exp += 1;
        }

        let prev_power_of_3 = 3u32.pow(next_exp - 1);
        if n < next_power_of_3 - prev_power_of_3 {
            n - prev_power_of_3
        } else {
            // next_power_of_3 - 2 * (next_power_of_3 - n)
            2 * n - next_power_of_3
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("5").unwrap(), 3);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2("5").unwrap(), 2);
        }
    }
}
