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

    use anyhow::{Result, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let counts = input.lines().map(str::parse::<u32>).try_fold(
            HashMap::<_, u32>::new(),
            |mut acc, line| {
                *acc.entry(line?).or_default() += 1;

                Ok::<_, anyhow::Error>(acc)
            },
        )?;
        if counts.len() < 3 {
            bail!("Not enough unique IDs from input: {}", input);
        }

        let mut ids = counts.keys().copied().collect::<Vec<_>>();

        ids.sort_unstable_by_key(|id| std::cmp::Reverse(counts[id]));

        Ok(ids.into_iter().take(3).product())
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let counts = input.lines().map(str::parse::<u32>).try_fold(
            HashMap::<_, u32>::new(),
            |mut acc, line| {
                *acc.entry(line?).or_default() += 1;

                Ok::<_, anyhow::Error>(acc)
            },
        )?;
        if counts.len() < 3 {
            bail!("Not enough unique IDs from input: {}", input);
        }

        let mut ids = counts.keys().copied().collect::<Vec<_>>();

        ids.sort_unstable_by_key(|id| counts[id]);

        Ok(ids.into_iter().take(3).product())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 186276);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 193050);
        }
    }
}
