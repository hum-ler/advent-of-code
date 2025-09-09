use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::{BTreeSet, HashSet};

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        find_64th_key(input, md5_hash)
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        find_64th_key(input, stretched_hash)
    }

    fn md5_hash(data: &str, data_suffix: u32) -> [u8; 16] {
        *md5::compute(format!("{}{}", data, data_suffix))
    }

    fn stretched_hash(data: &str, data_suffix: u32) -> [u8; 16] {
        let mut digest = md5::compute(format!("{}{}", data, data_suffix));

        for _ in 0..2016 {
            digest = md5::compute(to_lowercase_hex(*digest));
        }

        *digest
    }

    /// Converts a digest into the lowercase hex representation in ASCII.
    fn to_lowercase_hex(data: [u8; 16]) -> Vec<u8> {
        data.into_iter()
            .flat_map(|byte| [byte >> 4, byte & 15])
            .map(|byte| match byte {
                0..=9 => byte + b'0',
                0xa..=0xf => byte + b'a' - 0xa,
                _ => unreachable!(),
            })
            .collect()
    }

    /// Finds the 64th key using the given hashing algorithm.
    fn find_64th_key<T>(data: &str, algo: T) -> Result<u32>
    where
        T: Fn(&str, u32) -> [u8; 16],
    {
        let mut keys = BTreeSet::new();
        let mut triples: [HashSet<u32>; 16] = Default::default();
        let mut terminate: Option<u32> = None;

        for data_suffix in 0.. {
            // Check termination condition.
            if let Some(prev_terminate) = terminate {
                if prev_terminate == 0 {
                    break;
                } else {
                    terminate = Some(prev_terminate.saturating_sub(1));
                }
            }

            let nibbles = algo(data, data_suffix)
                .into_iter()
                .flat_map(|byte| [byte >> 4, byte & 15])
                .collect::<Vec<_>>();

            for window in nibbles.windows(5) {
                // Find a quintuple.
                if matches!(window, [a, b, c, d, e] if a == b && a== c && a==d && a==e) {
                    // Look at each recorded triple and either expire it, or add it as a key.
                    for triple in &triples[window[0] as usize] {
                        if triple + 1000 >= data_suffix {
                            keys.insert(*triple);

                            // Because keys can be added out of order, even if we hit 64 keys, we
                            // continue checking for another 1000 cycles to make sure that all the
                            // triplets collected are either validated or expired.
                            if keys.len() == 64 {
                                terminate = Some(1000);
                            }
                        }
                    }

                    triples[window[0] as usize].clear();
                }
            }

            // Stop adding triples if we are terminating.
            if terminate.is_none() {
                for window in nibbles.windows(3) {
                    // Find a triple.
                    if matches!(window, [a, b, c] if a == b && a == c) {
                        triples[window[0] as usize].insert(data_suffix);

                        break; // only the first triple counts
                    }
                }
            }
        }

        keys.into_iter()
            .nth(63)
            .ok_or(anyhow!("Cannot get 64th key"))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("abc").unwrap(), 22728);
        }

        #[test]
        #[ignore = "slow"]
        fn example_2() {
            assert_eq!(part_2("abc").unwrap(), 22551);
        }
    }
}
