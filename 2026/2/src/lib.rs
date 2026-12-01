use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::iter;

    use anyhow::{Result, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let Some(indices) = iter::once('r')
            .chain(input.chars())
            .map(waypoint_to_index)
            .collect::<Option<Vec<_>>>()
        else {
            bail!("Invalid waypoint in input: {}", input);
        };

        indices
            .array_windows()
            .map(|[from, to]| distance(from, to))
            .sum()
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let Some(mut indices) = iter::once('r')
            .chain(input.chars())
            .map(waypoint_to_index)
            .collect::<Option<Vec<_>>>()
        else {
            bail!("Invalid waypoint in input: {}", input);
        };

        indices.sort_unstable_by_key(|d| std::cmp::Reverse(*d));

        indices
            .array_windows()
            .map(|[from, to]| distance(from, to))
            .sum()
    }

    fn distance(from: &u8, to: &u8) -> Result<u32> {
        if !(0..=5).contains(from) {
            bail!("Invalid from: {}", from);
        }
        if !(0..=5).contains(to) {
            bail!("Invalid to: {}", to);
        }

        if from == to {
            Ok(6)
        } else if to > from {
            Ok((to - from) as u32)
        } else {
            Ok((6 + to - from) as u32)
        }
    }

    fn waypoint_to_index(waypoint: char) -> Option<u8> {
        match waypoint {
            'r' => Some(5), // set as largest index to make sorting in part 2 easier
            'o' => Some(0),
            'y' => Some(1),
            'g' => Some(2),
            'b' => Some(3),
            'v' => Some(4),
            _ => None,
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("obbvb").unwrap(), 16);
            assert_eq!(part_1("roygbv").unwrap(), 11);
            assert_eq!(part_1("vbgyor").unwrap(), 30);
            assert_eq!(part_1("vvvvvv").unwrap(), 35);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2("rybryb").unwrap(), 32);
            assert_eq!(part_2("vrvbvg").unwrap(), 33);
            assert_eq!(part_2("groovyyoyo").unwrap(), 55);
            assert_eq!(part_2("roygbvroygbvroygbv").unwrap(), 103);
        }
    }
}
