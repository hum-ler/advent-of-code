use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{collections::VecDeque, iter, num::ParseIntError};

    use anyhow::{Context, Result, bail};

    pub(super) fn part_1(input: &str) -> Result<i64> {
        let mut nums = input
            .lines()
            .enumerate()
            // (order, offset)
            .map(|(order, line)| Ok((order, line.parse::<i64>()?)))
            .collect::<Result<VecDeque<_>, ParseIntError>>()?;
        if nums.len() < 2 {
            bail!("nums is too short");
        }

        (0..nums.len()).try_for_each(|order| find_order_and_move_offset(order, &mut nums))?;

        // Bring 0 to the front.
        if let Some(pos) = nums.iter().position(|(_, offset)| *offset == 0) {
            rotate_left(&mut nums, pos);
        } else {
            bail!("Cannot find offset 0");
        }

        iter::repeat_n(1000, 3)
            .map(|pos| {
                rotate_left(&mut nums, pos);

                Some(nums.front()?.1)
            })
            .sum::<Option<i64>>()
            .context("Cannot get values from 1000th, 2000th, 3000th positions")
    }

    pub(super) fn part_2(input: &str) -> Result<i64> {
        let nums = input
            .lines()
            .enumerate()
            // (order, offset)
            .map(|(order, line)| Ok((order, line.parse::<i64>()?)))
            .collect::<Result<Vec<_>, ParseIntError>>()?;
        if nums.len() < 2 {
            bail!("nums is too short");
        }

        // Multiply by the descryption key.
        let mut nums = nums
            .into_iter()
            .map(|(order, offset)| (order, offset * 811589153))
            .collect::<VecDeque<_>>();

        (0..nums.len())
            .cycle()
            .take(nums.len() * 10)
            .try_for_each(|order| find_order_and_move_offset(order, &mut nums))?;

        // Bring 0 to the front.
        if let Some(pos) = nums.iter().position(|(_, offset)| *offset == 0) {
            rotate_left(&mut nums, pos);
        } else {
            bail!("Cannot find offset 0");
        }

        iter::repeat_n(1000, 3)
            .map(|pos| {
                rotate_left(&mut nums, pos);

                Some(nums.front()?.1)
            })
            .sum::<Option<i64>>()
            .context("Cannot get values from 1000th, 2000th, 3000th positions")
    }

    /// Locates the tuple with the given order and moves it by its offset along the list.
    fn find_order_and_move_offset(order: usize, nums: &mut VecDeque<(usize, i64)>) -> Result<()> {
        let Some(pos) = nums.iter().position(|(num_order, _)| *num_order == order) else {
            bail!("Cannot get pos for order: {}", order);
        };

        rotate_left(nums, pos);

        let Some((order, offset)) = nums.pop_front() else {
            bail!("Cannot pop front");
        };

        if offset > 0 {
            rotate_left(nums, offset.unsigned_abs() as usize);
        } else {
            rotate_right(nums, offset.unsigned_abs() as usize);
        }

        nums.push_front((order, offset));

        Ok(())
    }

    /// Helper function that rotates the given list to the left.
    fn rotate_left(nums: &mut VecDeque<(usize, i64)>, n: usize) {
        let len = nums.len();
        assert!(len > 0);

        nums.rotate_left(n % len);
    }

    /// Helper function that rotates the given list to the right.
    fn rotate_right(nums: &mut VecDeque<(usize, i64)>, n: usize) {
        let len = nums.len();
        assert!(len > 0);

        nums.rotate_right(n % len);
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"1
2
-3
3
-2
0
4";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 3);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 1623178306);
        }
    }
}
