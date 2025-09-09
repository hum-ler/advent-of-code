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
        let data = bits_from_str(input)?;

        let checksum = checksum(fill(data, 272))?;

        Ok(bits_to_string(checksum))
    }

    pub(super) fn part_2(input: &str) -> Result<String> {
        let data = bits_from_str(input)?;

        let checksum = checksum(fill(data, 35651584))?;

        Ok(bits_to_string(checksum))
    }

    fn bits_from_str(s: &str) -> Result<Vec<bool>> {
        s.chars()
            .map(|ch| match ch {
                '1' => Ok(true),
                '0' => Ok(false),
                _ => Err(anyhow!("Invalid bit: {}", ch)),
            })
            .collect()
    }

    /// Converts a Vec of bools into a String of '1' and '0's.
    fn bits_to_string(bits: Vec<bool>) -> String {
        bits.into_iter()
            .map(|bit| if bit { '1' } else { '0' })
            .collect()
    }

    /// Fills data to the given len.
    fn fill(mut data: Vec<bool>, len: usize) -> Vec<bool> {
        let mut data_extension = data.clone();
        data_extension.reverse();
        data_extension = data_extension.into_iter().map(|bit| !bit).collect();

        data.push(false);
        data.extend(data_extension);

        if data.len() >= len {
            data.truncate(len);

            data
        } else {
            fill(data, len)
        }
    }

    /// Calculates checksum for given data.
    fn checksum(mut data: Vec<bool>) -> Result<Vec<bool>> {
        if data.len() & 1 == 1 {
            return Err(anyhow!("Invalid data (len is odd): {}", data.len()));
        }

        data = data
            .chunks(2)
            .map(|chunk| chunk[0] == chunk[1])
            .collect::<Vec<_>>();

        if data.len() & 1 == 1 {
            Ok(data)
        } else {
            checksum(data)
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_1_a() {
            assert_eq!(fill(vec![true], 3), [true, false, false]);
            assert_eq!(fill(vec![false], 3), [false, false, true]);

            let input = bits_from_str("11111").unwrap();
            let data = fill(input, 11); // 2 * len + 1
            assert_eq!(bits_to_string(data), "11111000000");

            let input = bits_from_str("111100001010").unwrap();
            let data = fill(input, 25); // 2 * len + 1
            assert_eq!(bits_to_string(data), "1111000010100101011110000");
        }

        #[test]
        fn test_1_b() {
            let data = bits_from_str("110010110100").unwrap();
            assert_eq!(checksum(data).unwrap(), [true, false, false]);

            assert!(checksum(vec![true, false, false]).is_err())
        }

        #[test]
        fn test_1_c() {
            let input = bits_from_str("10000").unwrap();
            let data = fill(input, 20);
            let checksum = checksum(data).unwrap();

            assert_eq!(bits_to_string(checksum), "01100");
        }
    }
}
