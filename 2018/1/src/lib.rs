use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::HashSet;

    use anyhow::Result;

    pub(super) fn part_1(input: &str) -> Result<i32> {
        let frequencies = input
            .lines()
            .map(str::parse)
            .collect::<Result<Vec<_>, _>>()?;

        Ok(net_frequency(&frequencies))
    }

    pub(super) fn part_2(input: &str) -> Result<i32> {
        let frequencies = input
            .lines()
            .map(str::parse)
            .collect::<Result<Vec<_>, _>>()?;

        Ok(first_duplicate_net_frequency(&frequencies))
    }

    fn net_frequency(frequencies: &[i32]) -> i32 {
        frequencies.iter().sum()
    }

    fn first_duplicate_net_frequency(frequencies: &[i32]) -> i32 {
        let mut net_frequency = 0;
        let mut history = HashSet::new();
        history.insert(net_frequency);

        for frequency in frequencies.iter().cycle() {
            net_frequency += frequency;

            if !history.insert(net_frequency) {
                return net_frequency;
            }
        }

        unreachable!()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(net_frequency(&[1, -2, 3, 1]), 3);
            assert_eq!(net_frequency(&[1, 1, 1]), 3);
            assert_eq!(net_frequency(&[1, 1, -2]), 0);
            assert_eq!(net_frequency(&[-1, -2, -3]), -6);
        }

        #[test]
        fn example_2() {
            assert_eq!(first_duplicate_net_frequency(&[1, -2, 3, 1]), 2);
            assert_eq!(first_duplicate_net_frequency(&[1, -1]), 0);
            assert_eq!(first_duplicate_net_frequency(&[3, 3, 4, -2, -4]), 10);
            assert_eq!(first_duplicate_net_frequency(&[-6, 3, 8, 5, -6]), 5);
            assert_eq!(first_duplicate_net_frequency(&[7, 7, -2, -7, -4]), 14);
        }
    }
}
