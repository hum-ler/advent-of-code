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

    pub(super) fn part_1(input: &str) -> Result<i32> {
        input.chars().try_fold(0, |acc, ch| match ch {
            '(' => Ok(acc + 1),
            ')' => Ok(acc - 1),
            _ => Err(anyhow!("Invalid ch: {}", ch)),
        })
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let mut floor = 0;

        for (index, ch) in input.chars().enumerate() {
            match ch {
                '(' => floor += 1,
                ')' => floor -= 1,
                _ => bail!("Invalid ch: {}", ch),
            }

            if floor < 0 {
                return Ok(index + 1);
            }
        }

        Err(anyhow!("Never gone underground"))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("(())").unwrap(), 0);
            assert_eq!(part_1("()()").unwrap(), 0);
            assert_eq!(part_1("(((").unwrap(), 3);
            assert_eq!(part_1("(()(()(").unwrap(), 3);
            assert_eq!(part_1("))(((((").unwrap(), 3);
            assert_eq!(part_1("())").unwrap(), -1);
            assert_eq!(part_1("))(").unwrap(), -1);
            assert_eq!(part_1(")))").unwrap(), -3);
            assert_eq!(part_1(")())())").unwrap(), -3);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(")").unwrap(), 1);
            assert_eq!(part_2("()())").unwrap(), 5);
        }
    }
}
