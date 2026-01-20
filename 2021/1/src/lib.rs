use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::Result;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let depths = input
            .lines()
            .map(str::parse::<u32>)
            .collect::<Result<Vec<_>, _>>()?;

        Ok(depths.array_windows().filter(|[a, b]| b > a).count())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let depths = input
            .lines()
            .map(str::parse::<u32>)
            .collect::<Result<Vec<_>, _>>()?;

        let sliding_windows = depths
            .array_windows()
            .map(|[a, b, c]| a + b + c)
            .collect::<Vec<_>>();

        Ok(sliding_windows
            .array_windows()
            .filter(|[a, b]| b > a)
            .count())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"199
200
208
210
200
207
240
269
260
263";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 7);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 5);
        }
    }
}
