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

    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let mut adapters = input
            .lines()
            .map(str::parse::<u32>)
            .collect::<Result<Vec<_>, _>>()?;

        // Add the outlet.
        adapters.push(0);

        adapters.sort_unstable();

        // Add the actual device.
        let Some(&max) = adapters.last() else {
            bail!("Cannot retrieve last adapter");
        };
        adapters.push(max + 3);

        let (one_jolt_diffs, three_jolt_diffs) =
            adapters
                .windows(2)
                .try_fold((0, 0), |acc, window| match window[1] - window[0] {
                    0 => Err(anyhow!("Joltage gap is 0")),
                    1 => Ok((acc.0 + 1, acc.1)),
                    3 => Ok((acc.0, acc.1 + 1)),
                    4.. => Err(anyhow!("Joltage gap > 3")),
                    _ => Ok(acc),
                })?;

        Ok(one_jolt_diffs * three_jolt_diffs)
    }

    pub(super) fn part_2(input: &str) -> Result<u64> {
        let adapters = input
            .lines()
            .map(str::parse::<u64>)
            .collect::<Result<Vec<_>, _>>()?;

        count_combinations(&adapters)
    }

    fn count_combinations(adapters: &[u64]) -> Result<u64> {
        let mut adapters = adapters.to_vec();
        adapters.sort_unstable();

        let mut cache = HashMap::new();

        Ok(count_combinations_helper(0, &adapters, &mut cache))
    }

    fn count_combinations_helper(
        jolts: u64,
        sorted_adapters: &[u64],
        cache: &mut HashMap<u64, u64>,
    ) -> u64 {
        if cache.contains_key(&jolts) {
            return cache[&jolts];
        }

        if sorted_adapters.is_empty() {
            return 1;
        }

        let combinations = sorted_adapters
            .iter()
            .take_while(|adapter| *adapter - jolts <= 3)
            .enumerate()
            .map(|(index, adapter)| {
                count_combinations_helper(*adapter, &sorted_adapters[index + 1..], cache)
            })
            .sum();

        *cache.entry(jolts).or_insert(combinations)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT_A: &str = r"16
10
15
5
1
11
7
19
6
12
4";

        const INPUT_B: &str = r"28
33
18
42
31
14
46
20
48
47
24
23
49
45
19
38
39
11
1
32
25
35
8
17
7
9
4
2
34
10
3";

        #[test]
        fn example_1_a() {
            assert_eq!(part_1(INPUT_A).unwrap(), 35);
        }

        #[test]
        fn example_1_b() {
            assert_eq!(part_1(INPUT_B).unwrap(), 220);
        }

        #[test]
        fn example_2_a() {
            assert_eq!(part_2(INPUT_A).unwrap(), 8);
        }

        #[test]
        fn example_2_b() {
            assert_eq!(part_2(INPUT_B).unwrap(), 19208);
        }
    }
}
