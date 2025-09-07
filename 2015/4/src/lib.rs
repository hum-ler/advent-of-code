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

    pub(super) fn part_1(input: &str) -> Result<u32> {
        Ok(find_data_suffix(input, "00000"))
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        Ok(find_data_suffix(input, "000000"))
    }

    /// Finds the first *data suffix* that produces a digest with the given *prefix*.
    fn find_data_suffix(data_prefix: &str, digest_prefix: &str) -> u32 {
        for data_suffix in 1.. {
            let data = format!("{}{}", data_prefix, data_suffix);

            if format!("{:x}", md5::compute(data)).starts_with(digest_prefix) {
                return data_suffix;
            }
        }

        unreachable!()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        #[ignore = "slow"]
        fn example_1() {
            assert_eq!(part_1("abcdef").unwrap(), 609043);
            assert_eq!(part_1("pqrstuv").unwrap(), 1048970);
        }
    }
}
