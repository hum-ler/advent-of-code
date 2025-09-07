use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<String> {
        if input.len() != 8 {
            bail!("Invalid input (incorrect len): {}", input);
        }

        if !input.chars().all(|ch| ch.is_ascii_lowercase()) {
            bail!("Invalid input (must be ASCII lowercase): {}", input);
        }

        let mut password = input.as_bytes().to_vec();

        loop {
            increment(&mut password)?;

            if is_valid(&password) {
                break;
            }
        }

        Ok(String::from_utf8(password)?)
    }

    pub(super) fn part_2(input: &str) -> Result<String> {
        let mut password = part_1(input)?.as_bytes().to_vec();

        loop {
            increment(&mut password)?;

            if is_valid(&password) {
                break;
            }
        }

        Ok(String::from_utf8(password)?)
    }

    fn increment(password: &mut [u8]) -> Result<()> {
        for index in (0..password.len()).rev() {
            password[index] += 1;

            if password[index] <= b'z' {
                return Ok(());
            } else {
                password[index] = b'a';
            }
        }

        Err(anyhow!("Increment overflowed"))
    }

    fn is_valid(password: &[u8]) -> bool {
        contains_increasing_straight(password)
            && !contains_forbidden_letters(password)
            && contains_pairs(password)
    }

    fn contains_increasing_straight(password: &[u8]) -> bool {
        for window in password.windows(3) {
            if window[0] + 1 == window[1] && window[1] + 1 == window[2] {
                return true;
            }
        }

        false
    }

    fn contains_forbidden_letters(password: &[u8]) -> bool {
        password.contains(&b'i') || password.contains(&b'o') || password.contains(&b'l')
    }

    fn contains_pairs(password: &[u8]) -> bool {
        let pairs_indices = password
            .windows(2)
            .enumerate()
            .filter_map(|(index, window)| {
                if window[0] == window[1] {
                    Some(index)
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();

        // 3 or more pairs => at least 2 pairs are not overlapping.
        pairs_indices.len() > 2
            || (pairs_indices.len() == 2 && pairs_indices[0] + 1 != pairs_indices[1])
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("abcdefgh").unwrap(), "abcdffaa");
            assert_eq!(part_1("ghijklmn").unwrap(), "ghjaabcc");
        }

        #[test]
        fn test_1_a() {
            assert!(!is_valid(b"hijklmmn"));
            assert!(!is_valid(b"abbceffg"));
            assert!(!is_valid(b"abbcegjk"));
        }

        #[test]
        fn test_1_b() {
            assert!(increment(&mut [b'z'; 8]).is_err());
        }
    }
}
