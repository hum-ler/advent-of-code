use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::HashMap;

    use anyhow::{Result, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        if !input.is_ascii() {
            bail!("Input is not ASCII");
        }

        input.lines().map(find_min_instruction_len).sum()
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        if !input.is_ascii() {
            bail!("Input is not ASCII");
        }

        let barcode = input.replace('\n', "");

        find_min_instruction_len(&barcode)
    }

    fn find_min_instruction_len(barcode: &str) -> Result<usize> {
        let barcode = barcode.trim_matches('?');

        if barcode.len() < 2 {
            return Ok(1);
        }

        for mid in 1..barcode.len() {
            let Some((left, right)) = barcode.split_at_checked(mid) else {
                bail!("Cannot split barcode ({}) at mid ({})", barcode, mid);
            };

            if is_repeating_match(left, right) {
                return Ok(mid);
            }
        }

        Ok(barcode.len())
    }

    fn is_repeating_match(pattern: &str, haystack: &str) -> bool {
        let mut wildcards = HashMap::new(); // keeps track of wildcards that are already bound

        pattern
            .chars()
            .enumerate()
            .cycle()
            .zip(haystack.chars())
            .all(|((index, p), h)| {
                p == h || h == '?' || (p == '?' && *wildcards.entry(index).or_insert(h) == h)
            })
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

            assert_eq!(part_1(input).unwrap(), 16);
        }

        #[test]
        fn example_2() {
            let input = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

            assert_eq!(part_2(input).unwrap(), 16);
        }
    }
}
