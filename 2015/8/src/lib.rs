use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Result, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        input
            .lines()
            .map(|line| Ok(line.len() - in_memory_len(line)?))
            .sum()
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        input
            .lines()
            .map(|line| Ok(encode_len(line)? - line.len()))
            .sum()
    }

    /// Finds the len of the in-memory string.
    ///
    /// s must be in ASCII.
    fn in_memory_len(s: &str) -> Result<usize> {
        if !s.is_ascii() {
            bail!("Invalid input (not ASCII): {}", s);
        }

        // Strip the enclosing quotes.
        if !s.starts_with('"') || !s.ends_with('"') {
            bail!("Invalid input: {}", s);
        }
        let s = &s[1..s.len() - 1];

        let mut size = 0; // the running in-memory size
        let mut skip = 0; // iterations to skip when \ is encountered
        let mut iter = s.chars().peekable();
        while let Some(ch) = iter.next() {
            if skip > 0 {
                skip -= 1;
                continue;
            }

            if ch == '\\' {
                // Check the next char to determine the number of skips.
                match iter.peek() {
                    Some(&'x') => skip = 3,
                    Some(&'\\') | Some(&'"') => skip = 1,
                    _ => bail!("Cannot peek or invalid next char"),
                }
            }

            size += 1;
        }

        Ok(size)
    }

    /// Finds the len of the encoded string.
    ///
    /// s must be in ASCII.
    fn encode_len(s: &str) -> Result<usize> {
        if !s.is_ascii() {
            bail!("Invalid input (not ASCII): {}", s);
        }

        let escapables = s.chars().filter(|ch| matches!(ch, '\\' | '"')).count();

        Ok(s.len() + escapables + 2) // add the enclosing ""
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r#"""
"abc"
"aaa\"aaa"
"\x27""#;

            assert_eq!(part_1(input).unwrap(), 12);
        }

        #[test]
        fn example_2() {
            let input = r#"""
"abc"
"aaa\"aaa"
"\x27""#;

            assert_eq!(part_2(input).unwrap(), 19);
        }
    }
}
