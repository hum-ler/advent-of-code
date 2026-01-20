use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::HashMap;

    use anyhow::Result;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        // Note that internal timers are 0-based.

        let internal_timers = input
            .split_terminator(',')
            .map(str::parse::<u32>)
            .collect::<Result<Vec<_>, _>>()?;

        let mut cache = HashMap::new();

        Ok(internal_timers
            .into_iter()
            .map(|internal_timer| posterity(internal_timer, 80, &mut cache))
            .sum())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let internal_timers = input
            .split_terminator(',')
            .map(str::parse::<u32>)
            .collect::<Result<Vec<_>, _>>()?;

        let mut cache = HashMap::new();

        Ok(internal_timers
            .into_iter()
            .map(|internal_timer| posterity(internal_timer, 256, &mut cache))
            .sum())
    }

    /// Counts the fish itself (with internal_timer) plus all its descendants created within
    /// remaining_days.
    fn posterity(
        internal_timer: u32,
        remaining_days: u32,
        cache: &mut HashMap<(u32, u32), usize>,
    ) -> usize {
        if internal_timer >= remaining_days {
            return 1;
        }

        if let Some(cached_value) = cache.get(&(internal_timer, remaining_days)) {
            return *cached_value;
        }

        let posterity = 1 + children(internal_timer, remaining_days)
            .into_iter()
            .map(|remaining_days| posterity(8, remaining_days, cache))
            .sum::<usize>();

        *cache
            .entry((internal_timer, remaining_days))
            .or_insert(posterity)
    }

    /// Enumerates the remaining days when each child is created.
    fn children(internal_timer: u32, remaining_days: u32) -> impl IntoIterator<Item = u32> {
        let mut children = Vec::new();

        // Handle initial offset. Note that internal_timer is 0-based.
        let Some(mut remaining_days) = remaining_days.checked_sub(internal_timer + 1) else {
            return children;
        };
        children.push(remaining_days);

        // Get the rest of the children in a loop.
        while let Some(next_remaining_days) = remaining_days.checked_sub(7) {
            children.push(next_remaining_days);
            remaining_days = next_remaining_days;
        }

        children
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("3,4,3,1,2").unwrap(), 5934);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2("3,4,3,1,2").unwrap(), 26984457539);
        }
    }
}
