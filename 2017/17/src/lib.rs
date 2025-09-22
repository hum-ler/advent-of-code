use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::VecDeque;

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let steps = input.parse()?;

        spinlock(steps, 2018)
            .front()
            .copied()
            .ok_or(anyhow!("Cannot get element after last insert"))
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let steps = input.parse()?;

        let spinlock = spinlock(steps, 50000000);

        let Some(pos) = spinlock.iter().position(|value| *value == 0) else {
            return Err(anyhow!("Cannot find pos of 0"));
        };
        spinlock
            .get(pos + 1)
            .or_else(|| spinlock.front())
            .copied()
            .ok_or(anyhow!("Cannot get element after 0"))
    }

    fn spinlock(steps: usize, cycles: u32) -> VecDeque<u32> {
        if cycles == 0 {
            return VecDeque::new();
        }

        let mut spinlock = VecDeque::from_iter([0]);

        for index in 1..=cycles - 1 {
            spinlock.rotate_left(steps % spinlock.len());
            spinlock.push_back(index);
        }

        spinlock
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("3").unwrap(), 638);
        }
    }
}
