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

    pub(super) fn part_1(input: &str) -> Result<u32> {
        brackets_score(input)
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        garbage_chars(input)
    }

    fn brackets_score(stream: &str) -> Result<u32> {
        let mut iter = stream.chars();

        let mut brackets_score = 0;
        let mut nest_level = 0;
        while let Some(ch) = iter.next() {
            match ch {
                // Handle legal chars outside of garbage.
                '{' => nest_level += 1,
                '}' => {
                    brackets_score += nest_level;
                    nest_level -= 1;
                }
                ',' => {}

                // Handle garbage.
                '<' => {
                    while let Some(ch) = iter.next() {
                        match ch {
                            '!' => {
                                if iter.next().is_none() {
                                    return Err(anyhow!("Unexpected end of stream in garbage"));
                                }
                            }
                            '>' => break,
                            _ => {}
                        }
                    }
                }

                _ => return Err(anyhow!("Unhandled char: {}", ch)),
            }
        }

        Ok(brackets_score)
    }

    fn garbage_chars(stream: &str) -> Result<u32> {
        let mut iter = stream.chars();

        let mut garbage_chars = 0;
        while let Some(ch) = iter.next() {
            if ch == '<' {
                while let Some(ch) = iter.next() {
                    match ch {
                        '!' => {
                            if iter.next().is_none() {
                                return Err(anyhow!("Unexpected end of stream in garbage"));
                            }
                        }
                        '>' => break,
                        _ => garbage_chars += 1,
                    }
                }
            }
        }

        Ok(garbage_chars)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("{}").unwrap(), 1);
            assert_eq!(part_1("{{{}}}").unwrap(), 6);
            assert_eq!(part_1("{{},{}}").unwrap(), 5);
            assert_eq!(part_1("{{{},{},{{}}}}").unwrap(), 16);
            assert_eq!(part_1("{<a>,<a>,<a>,<a>}").unwrap(), 1);
            assert_eq!(part_1("{{<ab>},{<ab>},{<ab>},{<ab>}}").unwrap(), 9);
            assert_eq!(part_1("{{<!!>},{<!!>},{<!!>},{<!!>}}").unwrap(), 9);
            assert_eq!(part_1("{{<a!>},{<a!>},{<a!>},{<ab>}}").unwrap(), 3);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2("<>").unwrap(), 0);
            assert_eq!(part_2("<random characters>").unwrap(), 17);
            assert_eq!(part_2("<<<<>").unwrap(), 3);
            assert_eq!(part_2("<{!>}>").unwrap(), 2);
            assert_eq!(part_2("<!!>").unwrap(), 0);
            assert_eq!(part_2("<!!!>>").unwrap(), 0);
            assert_eq!(part_2(r#"<{o"i!a,<{i<a>"#).unwrap(), 10);
        }
    }
}
