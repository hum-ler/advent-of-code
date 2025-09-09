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

    pub(super) fn part_1(input: &str) -> Result<usize> {
        Ok(input.lines().filter(|&line| supports_tls(line)).count())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        Ok(input.lines().filter(|&line| supports_ssl(line)).count())
    }

    fn supports_tls(ip: &str) -> bool {
        let mut abba_outside_brackets = false;
        let mut abba_inside_brackets = false;

        ip.split_terminator(&['[', ']'])
            .enumerate()
            .for_each(|(index, token)| {
                let token = token.chars().collect::<Vec<_>>();

                // Does not iterate if token.len() < 4.
                token.windows(4).for_each(|window| match window {
                    &[a, b, c, d] if a != b && a == d && b == c => {
                        // The tokens alternate between outside and inside.
                        if index & 1 == 0 {
                            abba_outside_brackets = true;
                        } else {
                            abba_inside_brackets = true;
                        }
                    }
                    _ => {}
                });
            });

        abba_outside_brackets && !abba_inside_brackets
    }

    fn supports_ssl(ip: &str) -> bool {
        let mut aba = Vec::new();
        let mut bab = Vec::new();

        for (index, token) in ip.split_terminator(&['[', ']']).enumerate() {
            let token = token.chars().collect::<Vec<_>>();

            // Does not iterate if token.len() < 3.
            for window in token.windows(3) {
                match window {
                    &[a, b, c] if a != b && a == c => {
                        // The tokens alternate between outside and inside.
                        if index & 1 == 0 {
                            aba.push([a, b, a]);

                            if bab.contains(&[b, a, b]) {
                                return true;
                            }
                        } else {
                            bab.push([a, b, a]);

                            if aba.contains(&[b, a, b]) {
                                return true;
                            }
                        }
                    }
                    _ => {}
                }
            }
        }

        false
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("abba[mnop]qrst").unwrap(), 1);
            assert_eq!(part_1("abcd[bddb]xyyx").unwrap(), 0);
            assert_eq!(part_1("aaaa[qwer]tyui").unwrap(), 0);
            assert_eq!(part_1("ioxxoj[asdfgh]zxcvbn").unwrap(), 1);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2("aba[bab]xyz").unwrap(), 1);
            assert_eq!(part_2("xyx[xyx]xyx").unwrap(), 0);
            assert_eq!(part_2("aaa[kek]eke").unwrap(), 1);
            assert_eq!(part_2("zazbz[bzb]cdb").unwrap(), 1);
        }
    }
}
