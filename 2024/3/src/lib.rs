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
    use lazy_regex::{regex_captures_iter, regex_remove_all};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        regex_captures_iter!(r"mul\((\d{1,3}),(\d{1,3})\)", input)
            .map(|capture| {
                let (_, [left, right]) = capture.extract();

                let left = left.parse::<u32>()?;
                let right = right.parse::<u32>()?;

                Ok(left * right)
            })
            .sum()
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let cleaned = regex_remove_all!(r"(?s)don't\(\).*?($|do\(\))", input);

        regex_captures_iter!(r"mul\((\d{1,3}),(\d{1,3})\)", &cleaned)
            .map(|capture| {
                let (_, [left, right]) = capture.extract();

                let left = left.parse::<u32>()?;
                let right = right.parse::<u32>()?;

                Ok(left * right)
            })
            .sum()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = "xmul(2,4)%&mul[3,7]!@^do_not_mul(5,5)+mul(32,64]then(mul(11,8)mul(8,5))";

            assert_eq!(part_1(input).unwrap(), 161);
        }

        #[test]
        fn example_2() {
            let input = "xmul(2,4)&mul[3,7]!^don't()_mul(5,5)+mul(32,64](mul(11,8)undo()?mul(8,5))";

            assert_eq!(part_2(input).unwrap(), 48);
        }
    }
}
