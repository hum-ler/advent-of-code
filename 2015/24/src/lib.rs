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

    use anyhow::{Context, Result, bail};

    pub(super) fn part_1(input: &str) -> Result<u64> {
        // See https://en.wikipedia.org/wiki/Partition_problem.
        // See https://en.wikipedia.org/wiki/Multiway_number_partitioning.

        let mut packages = input
            .lines()
            .map(str::parse)
            .collect::<Result<Vec<_>, _>>()?;

        // The input is already sorted, so make use of it for greediness.
        packages.reverse();

        find_smallest_third(&packages)
    }

    pub(super) fn part_2(input: &str) -> Result<u64> {
        let mut packages = input
            .lines()
            .map(str::parse)
            .collect::<Result<Vec<_>, _>>()?;
        packages.reverse();

        find_smallest_quarter(&packages)
    }

    /// Finds the group with the fewest packages and the smallest quantum entanglement.
    ///
    /// Returns the quantum entanglement of the group.
    fn find_smallest_third(packages: &[u64]) -> Result<u64> {
        let sum = packages.iter().sum::<u64>();
        if !sum.is_multiple_of(3) {
            bail!(
                "Invalid total weight of packages (not divisible by 3): {}",
                sum
            );
        }
        let target = sum / 3;

        let mut min_group_size = usize::MAX;
        let mut valid_groups = Vec::new();
        let mut invalid_groups = Vec::new();
        find_smallest_third_helper(
            Vec::new(),
            packages,
            0,
            target,
            &mut min_group_size,
            &mut valid_groups,
            &mut invalid_groups,
        );

        valid_groups
            .into_iter()
            .filter(|group| group.len() == min_group_size)
            .map(|group| group.iter().product())
            .min()
            .context("Cannot find smallest group with min quantum entanglement")
    }

    /// Finds groups with the fewest packages.
    ///
    /// It is assumed that combined weight of packages is 3 x target.
    ///
    /// After calling this function, to retrieve the smallest groups, filter the valid_groups by
    /// checking group len == min_group_size.
    fn find_smallest_third_helper(
        first_group: Vec<u64>,
        packages: &[u64],
        index: usize,
        target: u64,
        min_group_size: &mut usize,
        valid_groups: &mut Vec<Vec<u64>>,
        invalid_groups: &mut Vec<Vec<u64>>,
    ) {
        let sum = first_group.iter().sum::<u64>();
        let count = first_group.len();

        if sum > target {
            return;
        }
        if count > *min_group_size {
            return;
        }

        if sum == target {
            // Found a group.

            // Check the caches.
            if valid_groups.contains(&first_group) || invalid_groups.contains(&first_group) {
                return;
            }

            // Determine whether the group is part of a valid 3-group split -- the remaining
            // packages must be splittable into 2 groups.
            let mut remainder = packages.to_vec();
            remainder.retain(|package| !first_group.contains(package));
            if let Some((mut second_group, mut third_group)) =
                find_any_halves_helper(Vec::new(), Vec::new(), &remainder, target)
            {
                *min_group_size = min(*min_group_size, count);
                valid_groups.push(first_group.clone());

                if second_group.len() <= *min_group_size {
                    *min_group_size = min(*min_group_size, second_group.len());
                    second_group.sort_unstable_by(|a, b| b.cmp(a));
                    valid_groups.push(second_group);
                }
                if third_group.len() <= *min_group_size {
                    *min_group_size = min(*min_group_size, third_group.len());
                    third_group.sort_unstable_by(|a, b| b.cmp(a));
                    valid_groups.push(third_group);
                }
            } else {
                // This is actually unreachable because the packages are sorted and all distinct.

                invalid_groups.push(first_group.clone());
            }
        }

        if index >= packages.len() {
            return;
        }

        let mut extended_first_group = first_group.clone();
        extended_first_group.push(packages[index]);
        find_smallest_third_helper(
            extended_first_group,
            packages,
            index + 1,
            target,
            min_group_size,
            valid_groups,
            invalid_groups,
        );

        find_smallest_third_helper(
            first_group,
            packages,
            index + 1,
            target,
            min_group_size,
            valid_groups,
            invalid_groups,
        );
    }

    /// Finds the group with the fewest packages and the smallest quantum entanglement.
    ///
    /// Returns the quantum entanglement of the group.
    fn find_smallest_quarter(packages: &[u64]) -> Result<u64> {
        let sum = packages.iter().sum::<u64>();
        if sum & 3 != 0 {
            bail!(
                "Invalid total weight of packages (not divisible by 4): {}",
                sum
            );
        }
        let target = sum / 4;

        let mut min_group_size = usize::MAX;
        let mut valid_groups = Vec::new();
        let mut invalid_groups = Vec::new();
        find_smallest_quarter_helper(
            Vec::new(),
            packages,
            0,
            target,
            &mut min_group_size,
            &mut valid_groups,
            &mut invalid_groups,
        );

        valid_groups
            .into_iter()
            .filter(|group| group.len() == min_group_size)
            .map(|group| group.iter().product())
            .min()
            .context("Cannot find smallest group with min quantum entanglement")
    }

    /// Finds groups with the fewest packages.
    ///
    /// It is assumed that combined weight of packages is 4 x target.
    ///
    /// After calling this function, to retrieve the smallest groups, filter the valid_groups by
    /// checking group len == min_group_size.
    fn find_smallest_quarter_helper(
        first_group: Vec<u64>,
        packages: &[u64],
        index: usize,
        target: u64,
        min_group_size: &mut usize,
        valid_groups: &mut Vec<Vec<u64>>,
        invalid_groups: &mut Vec<Vec<u64>>,
    ) {
        let sum = first_group.iter().sum::<u64>();
        let count = first_group.len();

        if sum > target {
            return;
        }
        if count > *min_group_size {
            return;
        }

        if sum == target {
            // Found a group.

            // Check the caches.
            if valid_groups.contains(&first_group) || invalid_groups.contains(&first_group) {
                return;
            }

            // Verify whether the remaining packages can be split into 3 groups.
            let mut remainder = packages.to_vec();
            remainder.retain(|package| !first_group.contains(package));
            if let Some((mut second_group, mut third_group, mut fourth_group)) =
                find_any_thirds_helper(Vec::new(), Vec::new(), &remainder, target)
            {
                *min_group_size = min(*min_group_size, count);
                valid_groups.push(first_group.clone());

                if second_group.len() <= *min_group_size {
                    *min_group_size = min(*min_group_size, second_group.len());
                    second_group.sort_unstable_by(|a, b| b.cmp(a));
                    valid_groups.push(second_group);
                }
                if third_group.len() <= *min_group_size {
                    *min_group_size = min(*min_group_size, third_group.len());
                    third_group.sort_unstable_by(|a, b| b.cmp(a));
                    valid_groups.push(third_group);
                }
                if fourth_group.len() <= *min_group_size {
                    *min_group_size = min(*min_group_size, fourth_group.len());
                    fourth_group.sort_unstable_by(|a, b| b.cmp(a));
                    valid_groups.push(fourth_group);
                }
            } else {
                // This is actually unreachable because the packages are sorted and all distinct.

                invalid_groups.push(first_group.clone());
            }
        }

        if index >= packages.len() {
            return;
        }

        let mut extended_first_group = first_group.clone();
        extended_first_group.push(packages[index]);
        find_smallest_quarter_helper(
            extended_first_group,
            packages,
            index + 1,
            target,
            min_group_size,
            valid_groups,
            invalid_groups,
        );

        find_smallest_quarter_helper(
            first_group,
            packages,
            index + 1,
            target,
            min_group_size,
            valid_groups,
            invalid_groups,
        );
    }

    /// Finds any division of packages into 2 halves of equal weight.
    ///
    /// It is assumed the combined weight of packages is 2 x target.
    ///
    /// Returns None if no equal split can be found.
    fn find_any_halves_helper(
        left_half: Vec<u64>,
        right_half: Vec<u64>,
        packages: &[u64],
        target: u64,
    ) -> Option<(Vec<u64>, Vec<u64>)> {
        let sum = left_half.iter().sum::<u64>();

        if sum == target {
            let mut right_half = right_half.clone();
            right_half.extend_from_slice(packages);
            return Some((left_half, right_half));
        }

        if sum > target {
            return None;
        }

        if packages.is_empty() {
            return None;
        }

        let mut extended_left_half = left_half.clone();
        extended_left_half.push(packages[0]);
        let mut extended_right_half = right_half.clone();
        extended_right_half.push(packages[0]);
        find_any_halves_helper(extended_left_half, right_half, &packages[1..], target).or_else(
            || find_any_halves_helper(left_half, extended_right_half, &packages[1..], target),
        )
    }

    /// Finds any division of packages into 3 thirds of equal weight.
    ///
    /// It is assumed the combined weight of packages in 3 x target.
    ///
    /// Returns None if no equal split can be found.
    fn find_any_thirds_helper(
        first_group: Vec<u64>,
        second_third_groups: Vec<u64>,
        packages: &[u64],
        target: u64,
    ) -> Option<(Vec<u64>, Vec<u64>, Vec<u64>)> {
        let sum = first_group.iter().sum::<u64>();

        if sum == target {
            let mut second_third_groups = second_third_groups.clone();
            second_third_groups.extend_from_slice(packages);
            if let Some((second_group, third_group)) =
                find_any_halves_helper(Vec::new(), Vec::new(), &second_third_groups, target)
            {
                return Some((first_group, second_group, third_group));
            } else {
                return None;
            }
        }

        if sum > target {
            return None;
        }

        if packages.is_empty() {
            return None;
        }

        let mut extended_first_group = first_group.clone();
        extended_first_group.push(packages[0]);
        let mut extended_second_third_groups = second_third_groups.clone();
        extended_second_third_groups.push(packages[0]);
        find_any_thirds_helper(
            extended_first_group,
            second_third_groups,
            &packages[1..],
            target,
        )
        .or_else(|| {
            find_any_thirds_helper(
                first_group,
                extended_second_third_groups,
                &packages[1..],
                target,
            )
        })
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"1
2
3
4
5
7
8
9
10
11";

            assert_eq!(part_1(input).unwrap(), 99);
        }

        #[test]
        fn example_2() {
            let input = r"1
2
3
4
5
7
8
9
10
11";

            assert_eq!(part_2(input).unwrap(), 44);
        }
    }
}
