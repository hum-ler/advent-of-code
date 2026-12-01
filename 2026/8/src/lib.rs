use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Context, Result, bail};

    pub(super) fn part_1(input: &str) -> Result<String> {
        let spec = PasswordSpec::try_from(input)?;

        grow_password_from_spec(&spec)
    }

    pub(super) fn part_2(input: &str) -> Result<String> {
        //  (i) n characters are added at step n.
        //      => n(n + 1) / 2 + seed_len <= 100000000000000 + start + len
        // (ii) the nth step copies from position n onwards for a length of n characters.
        //
        // At such a large n, brute-forcing is still not doable.
        //
        // Using 1-based indexing, f(x), x >= 1 and S = seed_len, n = step:
        // | Step | Added | Maps              |
        // |------|-------|-------------------|
        // | 1    | 1     | f(S +  1) = f( 1) |
        // | 2    | 2     | f(S +  2) = f( 3) |
        // |      |       | f(S +  3) = f( 2) |
        // | 3    | 3     | f(S +  4) = f( 5) |
        // |      |       | f(S +  5) = f( 4) |
        // |      |       | f(S +  6) = f( 3) |
        // | 4    | 4     | f(S +  7) = f( 7) |
        // |      |       | f(S +  8) = f( 6) |
        // |      |       | f(S +  9) = f( 5) |
        // |      |       | f(S + 10) = f( 4) |
        //
        // Let character count *before* step n be N = ((n - 1)((n - 1) + 1)) / 2, n >= 1.
        //
        // LHS: to calculate n from x
        //                       N < x - S
        //                 n^2 - n < 2 * (x - S)
        //   n^2 - n - 2 * (x - S) < 0
        //
        // RHS: to calculate x_i from n, N and x
        //   offset = (x - S) - N
        //      x_i = n + (n - offset)

        let mut spec = PasswordSpec::try_from(input)?;
        spec.start += 100000000000000;

        (spec.start..spec.start + spec.len)
            .map(|pos| password_char_at(pos, spec.seed))
            .collect::<Option<_>>()
            .context("Cannot generate password")
    }

    struct PasswordSpec<'a> {
        seed: &'a str,
        start: usize,
        len: usize,
    }

    impl<'a> TryFrom<&'a str> for PasswordSpec<'a> {
        type Error = anyhow::Error;

        fn try_from(value: &'a str) -> std::result::Result<Self, Self::Error> {
            if !value.is_ascii() {
                bail!("Input is not ASCII");
            }

            let lines = value.lines().collect::<Vec<_>>();
            if lines.len() != 3
                || !lines[0].starts_with("Seed: ")
                || !lines[1].starts_with("Password start: ")
                || !lines[2].starts_with("Password length: ")
            {
                bail!("Invalid input: {}", value);
            }

            let Some(seed) = lines[0].strip_prefix("Seed: ") else {
                bail!("Cannot extract seed from input: {}", lines[0]);
            };
            if seed.is_empty() {
                bail!("Empty seed");
            }

            let Some(start) = lines[1].strip_prefix("Password start: ") else {
                bail!("Cannot extract start from input: {}", lines[1]);
            };

            let start = start.parse()?;
            if start == 0 {
                bail!("Invalid start: {}", start);
            }

            let Some(len) = lines[2].strip_prefix("Password length: ") else {
                bail!("Cannot extract len from input: {}", lines[2]);
            };

            let len = len.parse()?;
            if len == 0 {
                bail!("Invalid len: {}", len);
            }

            Ok(Self { seed, start, len })
        }
    }

    fn grow_password_from_spec(spec: &PasswordSpec) -> Result<String> {
        assert!(spec.start > 0);
        assert!(spec.len > 0);

        let mut chars = spec.seed.chars().collect::<Vec<_>>();

        let mut step = 0;

        while chars.len() < spec.start + spec.len - 1 {
            let ext = chars[step..step + step + 1]
                .iter()
                .rev()
                .copied()
                .collect::<Vec<_>>();

            chars.extend(ext);

            step += 1;
        }

        Ok(chars[spec.start - 1..spec.start + spec.len - 1]
            .iter()
            .collect())
    }

    /// Find the password character at the given position (1-based).
    fn password_char_at(pos: usize, seed: &str) -> Option<char> {
        if pos == 0 {
            return None;
        }

        if pos <= seed.len() {
            return seed.chars().nth(pos - 1);
        }

        // Find approximate n using quadratic formula.
        let mut n = 1 + (1 + 4 * 2 * (pos - seed.len())).isqrt() / 2;

        // Nudge towards correct n and N.
        while n * (n + 1) / 2 < pos - seed.len() {
            n = n.checked_add(1)?;
        }

        let mut chars_before_n = n * (n - 1) / 2;

        while chars_before_n >= pos - seed.len() {
            n = n.checked_sub(1)?;
            chars_before_n = n * n.checked_sub(1)? / 2;
        }

        // Find x_i.
        let offset = pos - seed.len() - chars_before_n;
        let x_i = n + n - offset;

        password_char_at(x_i, seed)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "Seed: abcde
Password start: 60
Password length: 8";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), "dceacbed");
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), "edebcaac");
        }
    }
}
