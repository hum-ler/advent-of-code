use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{cmp::Reverse, collections::HashMap};

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<String> {
        input
            .lines()
            .fold(Vec::<HashMap<char, u32>>::new(), |mut acc, line| {
                // Create a freq table for each index.
                line.char_indices().for_each(|(index, ch)| {
                    if acc.len() <= index {
                        acc.push(HashMap::new());
                    }

                    *acc[index].entry(ch).or_default() += 1;
                });

                acc
            })
            .into_iter()
            .map(|freq| {
                // Find the (first) most freq char.
                let mut freq = freq.into_iter().collect::<Vec<_>>();
                freq.sort_unstable_by_key(|b| Reverse(b.1));

                freq.first().map(|t| t.0)
            })
            .collect::<Option<String>>()
            .ok_or(anyhow!("Cannot combine most freq chars"))
    }

    pub(super) fn part_2(input: &str) -> Result<String> {
        input
            .lines()
            .fold(Vec::<HashMap<char, u32>>::new(), |mut acc, line| {
                // Create a freq table for each index.
                line.char_indices().for_each(|(index, ch)| {
                    if acc.len() <= index {
                        acc.push(HashMap::new());
                    }

                    *acc[index].entry(ch).or_default() += 1;
                });

                acc
            })
            .into_iter()
            .map(|freq| {
                // Find the (first) least freq char.
                let mut freq = freq.into_iter().collect::<Vec<_>>();
                freq.sort_unstable_by_key(|t| t.1);

                freq.first().map(|t| t.0)
            })
            .collect::<Option<String>>()
            .ok_or(anyhow!("Cannot combine least freq chars"))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"eedadn
drvtee
eandsr
raavrd
atevrs
tsrnev
sdttsa
rasrtv
nssdts
ntnada
svetve
tesnvt
vntsnd
vrdear
dvrsen
enarar";

            assert_eq!(part_1(input).unwrap(), "easter");
        }

        #[test]
        fn example_2() {
            let input = r"eedadn
drvtee
eandsr
raavrd
atevrs
tsrnev
sdttsa
rasrtv
nssdts
ntnada
svetve
tesnvt
vntsnd
vrdear
dvrsen
enarar";

            assert_eq!(part_2(input).unwrap(), "advent");
        }
    }
}
