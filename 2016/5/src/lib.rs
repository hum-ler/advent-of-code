use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<String> {
        Ok((0..8)
            .scan(0, |state, _| {
                let (data_suffix, digest) = find_digest_with_prefix(input, *state, "00000");

                *state = data_suffix + 1;

                digest.chars().skip(5).take(1).next()
            })
            .collect::<String>())
    }

    pub(super) fn part_2(input: &str) -> Result<String> {
        let mut password = [None; 8];
        let mut next_data_suffix = 0;
        loop {
            let (data_suffix, digest) = find_digest_with_prefix(input, next_data_suffix, "00000");

            next_data_suffix = data_suffix + 1;

            let mut iter = digest.chars().skip(5);

            if let Some(pos) = iter.next()
                && let Some(pos) = pos.to_digit(16)
                && (0..8).contains(&pos)
            {
                password[pos as usize] = password[pos as usize].or_else(|| iter.next());

                if password.iter().all(|ch| ch.is_some()) {
                    break;
                }
            }
        }

        password
            .into_iter()
            .collect::<Option<String>>()
            .ok_or(anyhow!("Cannot combine password"))
    }

    /// Generates MD5 digests by combining data_prefix with an increasing numeric data suffix.
    ///
    /// Returns the first digest that matches the given digest_prefix, and the associated data
    /// suffix number.
    ///
    /// Use from_data_suffix to set the first numeric data suffix to check.
    fn find_digest_with_prefix(
        data_prefix: &str,
        from_data_suffix: u32,
        digest_prefix: &str,
    ) -> (u32, String) {
        for data_suffix in from_data_suffix.. {
            let data = format!("{}{}", data_prefix, data_suffix);

            let digest = format!("{:x}", md5::compute(data));

            if digest.starts_with(digest_prefix) {
                return (data_suffix, digest);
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
            assert_eq!(part_1("abc").unwrap(), "18f47a30");
        }

        #[test]
        #[ignore = "slow"]
        fn example_2() {
            assert_eq!(part_2("abc").unwrap(), "05ace8e3");
        }
    }
}
