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

    pub(super) fn part_1(input: &str) -> Result<usize> {
        decompressed_len(input)
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        recursive_decompressed_len(input)
    }

    fn decompressed_len(s: &str) -> Result<usize> {
        let mut decompressed_len = 0;
        let iter = &mut s.chars();
        while let Some(ch) = iter.next() {
            match ch {
                ch if ch.is_whitespace() => {}
                '(' => {
                    let (len, count) = parse_marker(iter)?;

                    let Some(_) = iter.nth(len - 1) else {
                        return Err(anyhow!("Cannot advance iter by len without exhaustion"));
                    };

                    decompressed_len += len * count;
                }
                _ => decompressed_len += 1,
            }
        }

        Ok(decompressed_len)
    }

    /// Parses a marker (len x count) at the start of the given iterator.
    ///
    /// Assumes the calling function has already removed the opening '('. This function then returns
    /// the iterator after consuming the closing ')'.
    fn parse_marker<T: Iterator<Item = char>>(iter: &mut T) -> Result<(usize, usize)> {
        let marker = iter.take_while(|ch| *ch != ')').collect::<String>();

        let Some((len, count)) = marker.split_once('x') else {
            return Err(anyhow!("Cannot split input into len and count: {}", marker));
        };

        let len = len.parse()?;
        let count = count.parse()?;

        Ok((len, count))
    }

    fn recursive_decompressed_len(s: &str) -> Result<usize> {
        recursive_decompressed_len_helper(&mut s.chars())
    }

    fn recursive_decompressed_len_helper<T: Iterator<Item = char>>(iter: &mut T) -> Result<usize> {
        let mut decompressed_len = 0;
        while let Some(ch) = iter.next() {
            match ch {
                ch if ch.is_whitespace() => {}
                '(' => {
                    let (len, count) = parse_marker(iter)?;

                    // Collect and create a new Iterator.
                    let substring = iter.take(len).collect::<String>();
                    let substring_len = recursive_decompressed_len_helper(&mut substring.chars())?;

                    decompressed_len += substring_len * count;
                }
                _ => decompressed_len += 1,
            }
        }

        Ok(decompressed_len)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("ADVENT").unwrap(), 6);
            assert_eq!(part_1("A(1x5)BC").unwrap(), 7);
            assert_eq!(part_1("(3x3)XYZ").unwrap(), 9);
            assert_eq!(part_1("A(2x2)BCD(2x2)EFG").unwrap(), 11);
            assert_eq!(part_1("(6x1)(1x3)A").unwrap(), 6);
            assert_eq!(part_1("X(8x2)(3x3)ABCY").unwrap(), 18);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2("(3x3)XYZ").unwrap(), 9);
            assert_eq!(part_2("X(8x2)(3x3)ABCY").unwrap(), 20);
            assert_eq!(
                part_2("(27x12)(20x12)(13x14)(7x10)(1x12)A").unwrap(),
                241920
            );
            assert_eq!(
                part_2("(25x3)(3x3)ABC(2x3)XY(5x2)PQRSTX(18x9)(3x2)TWO(5x7)SEVEN").unwrap(),
                445
            );
        }
    }
}
