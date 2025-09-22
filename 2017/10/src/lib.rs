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

    use aoc_2017_knot_hash::{knot_hash, process_circular_list};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let lengths = input
            .split_terminator(',')
            .map(str::parse::<usize>)
            .collect::<Result<Vec<_>, _>>()?;

        find_product_of_first_2_elements(256, &lengths)
    }

    pub(super) fn part_2(input: &str) -> Result<String> {
        knot_hash(input)
    }

    /// Creates a circular list of the given size, processes it with lengths using the "Knot Hash"
    /// method, and then calculates the product of the first 2 elements in the list.
    fn find_product_of_first_2_elements(size: usize, lengths: &[usize]) -> Result<u32> {
        if size < 2 {
            return Err(anyhow!("Invalid size (too small): {}", size));
        }

        if size == 2 {
            return Ok(0);
        }

        let mut list = VecDeque::from_iter(0..size as u32);
        let mut start_ptr = 0;
        let mut skip = 0;
        process_circular_list(&mut list, &mut start_ptr, &mut skip, lengths)?;

        // Rotate to the "start" of the list and multiply the first 2 elements.
        list.rotate_left(start_ptr);
        Ok(list[0] * list[1])
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(
                find_product_of_first_2_elements(5, &[3, 4, 1, 5]).unwrap(),
                12
            );
        }
    }
}
