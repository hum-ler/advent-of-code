use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::cmp::min;

    use anyhow::Result;
    use itertools::Itertools;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let containers = input
            .lines()
            .map(str::parse)
            .collect::<Result<Vec<_>, _>>()?;

        Ok(count_combinations(150, &containers))
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let containers = input
            .lines()
            .map(str::parse)
            .collect::<Result<Vec<_>, _>>()?;

        Ok(fewest_containers(150, &containers))
    }

    /// Counts the combinations of containers that store vol exactly.
    fn count_combinations(vol: u32, containers: &[u32]) -> usize {
        if vol == 0 {
            return 1;
        }

        if containers.is_empty() {
            return 0;
        }

        // Utilise the next container.
        let container = if containers[0] <= vol {
            count_combinations(vol - containers[0], &containers[1..])
        } else {
            0
        };

        container + count_combinations(vol, &containers[1..])
    }

    /// Counts the combinations that uses the fewest containers.
    fn fewest_containers(vol: u32, containers: &[u32]) -> usize {
        let mut shortest_combination_len_so_far = containers.len();
        let mut found_combinations = Vec::new();
        list_combinations(
            Vec::new(),
            vol,
            containers,
            &mut shortest_combination_len_so_far,
            &mut found_combinations,
        );

        found_combinations
            .into_iter()
            .min_set_by_key(|combination| combination.len())
            .len()
    }

    /// Reports all combinations of containers that store vol exactly.
    ///
    /// Combinations are stored in found_combinations. shortest_combination_len_so_far is used to
    /// quickly eliminate combinations that cannot be fewest.
    fn list_combinations(
        combination: Vec<u32>,
        vol: u32,
        containers: &[u32],
        shortest_combination_len_so_far: &mut usize,
        found_combinations: &mut Vec<Vec<u32>>,
    ) {
        let sum = combination.iter().sum::<u32>();
        let len = combination.len();

        if sum == vol {
            *shortest_combination_len_so_far = min(*shortest_combination_len_so_far, len);
            found_combinations.push(combination.clone());
        }

        if sum >= vol || len >= *shortest_combination_len_so_far || containers.is_empty() {
            return;
        }

        // Include the next container.
        let mut extended_combination = combination.clone();
        extended_combination.push(containers[0]);
        list_combinations(
            extended_combination,
            vol,
            &containers[1..],
            shortest_combination_len_so_far,
            found_combinations,
        );

        // Exclude the next container.
        list_combinations(
            combination,
            vol,
            &containers[1..],
            shortest_combination_len_so_far,
            found_combinations,
        );
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(count_combinations(25, &[20, 15, 10, 5, 5]), 4);
        }

        #[test]
        fn example_2() {
            assert_eq!(fewest_containers(25, &[20, 15, 10, 5, 5]), 3);
        }
    }
}
