use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        if !input.is_ascii() {
            bail!("Invalid input (not ASCII): {}", input);
        }

        let Some(bits) = input.lines().next().map(str::len) else {
            bail!("Cannot get bit count");
        };
        if bits == 0 || bits >= 32 {
            bail!("Unsupported bit count: {}", bits);
        }

        let nums = input
            .lines()
            .map(|line| u32::from_str_radix(line, 2))
            .collect::<Result<Vec<_>, _>>()?;

        let gamma_rate = find_gamma_rate(bits, &nums);
        let epsilon_rate = !gamma_rate & ((1 << bits) - 1);

        Ok(gamma_rate * epsilon_rate)
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        if !input.is_ascii() {
            bail!("Invalid input (not ASCII): {}", input);
        }

        let Some(bits) = input.lines().next().map(str::len) else {
            bail!("Cannot get bit count");
        };
        if bits == 0 || bits >= 32 {
            bail!("Unsupported bit count: {}", bits);
        }

        let nums = input
            .lines()
            .map(|line| u32::from_str_radix(line, 2))
            .collect::<Result<Vec<_>, _>>()?;

        let oxygen_gen_rating = find_oxygen_gen_rating(bits, &nums)?;
        let co2_scrubber_rating = find_co2_scrubber_rating(bits, &nums)?;

        Ok(oxygen_gen_rating * co2_scrubber_rating)
    }

    fn find_gamma_rate(bits: usize, nums: &[u32]) -> u32 {
        nums.iter()
            .fold(vec![0i32; bits], |mut acc, num| {
                acc.iter_mut().rev().enumerate().for_each(|(bit, count)| {
                    let mask = 1 << bit;

                    if num & mask == mask {
                        *count += 1;
                    } else {
                        *count -= 1;
                    }
                });

                acc
            })
            .into_iter()
            .map(|bit| bit.is_positive() as u32)
            .fold(0, |acc, bit| (acc << 1) | bit)
    }

    fn find_oxygen_gen_rating(bits: usize, nums: &[u32]) -> Result<u32> {
        let mut nums = nums.to_vec();

        for bit in (0..bits).rev() {
            if nums.len() <= 1 {
                break;
            }

            let mask = 1 << bit;

            let count = nums.iter().fold(
                0i32,
                |acc, num| {
                    if num & mask == mask { acc + 1 } else { acc - 1 }
                },
            );

            nums.retain(|num| count.is_negative() ^ (num & mask == mask))
        }

        if nums.len() != 1 {
            bail!("Cannot find single oxygen gen rating");
        }

        nums.first()
            .copied()
            .ok_or_else(|| anyhow!("Cannot extract oxygen gen rating"))
    }

    fn find_co2_scrubber_rating(bits: usize, nums: &[u32]) -> Result<u32> {
        let mut nums = nums.to_vec();

        for bit in (0..bits).rev() {
            if nums.len() <= 1 {
                break;
            }

            let mask = 1 << bit;

            let count = nums.iter().fold(
                0i32,
                |acc, num| {
                    if num & mask == mask { acc + 1 } else { acc - 1 }
                },
            );

            nums.retain(|num| count.is_negative() ^ (num & mask == 0))
        }

        if nums.len() != 1 {
            bail!("Cannot find single CO_2 scrubber rating");
        }

        nums.first()
            .copied()
            .ok_or_else(|| anyhow!("Cannot extract CO_2 scrubber rating"))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"00100
11110
10110
10111
10101
01111
00111
11100
10000
11001
00010
01010";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 198);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 230);
        }
    }
}
