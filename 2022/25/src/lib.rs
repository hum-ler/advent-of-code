use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

mod solution {
    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<String> {
        input
            .lines()
            .map(snafu_to_decimal)
            .sum::<Result<_>>()
            .and_then(decimal_to_snafu)
    }

    fn snafu_to_decimal(snafu: &str) -> Result<u64> {
        if snafu.is_empty() {
            bail!("Input is empty");
        }

        snafu
            .chars()
            .rev()
            .enumerate()
            .try_fold(
                (0, false),
                |(cumulative_decimal, prev_borrow), (power, ch)| {
                    let (pental_digit, next_borrow) = match (ch, prev_borrow) {
                        ('0', false) => (0, false),
                        ('1', false) => (1, false),
                        ('2', false) => (2, false),
                        ('=', false) => (3, true),
                        ('-', false) => (4, true),
                        ('0', true) => (4, true),
                        ('1', true) => (0, false),
                        ('2', true) => (1, false),
                        ('=', true) => (2, true),
                        ('-', true) => (3, true),
                        _ => bail!("Invalid snafu digit: {}", ch),
                    };

                    Ok((
                        pental_digit * 5u64.pow(power.try_into()?) + cumulative_decimal,
                        next_borrow,
                    ))
                },
            )
            .and_then(|(decimal, borrow)| {
                if borrow {
                    Err(anyhow!("Leftover borrow"))
                } else {
                    Ok(decimal)
                }
            })
    }

    fn decimal_to_snafu(decimal: u64) -> Result<String> {
        std::iter::successors(Some(decimal), |d| {
            let d = d / 5;

            (d > 0).then_some(d)
        })
        .map(|d| d % 5)
        .try_fold(
            (String::new(), false),
            |(cumulative_snafu, prev_carry), pental_digit| {
                let (snafu_digit, next_carry) = match (pental_digit, prev_carry) {
                    (0, false) => ('0', false),
                    (1, false) => ('1', false),
                    (2, false) => ('2', false),
                    (3, false) => ('=', true),
                    (4, false) => ('-', true),
                    (0, true) => ('1', false),
                    (1, true) => ('2', false),
                    (2, true) => ('=', true),
                    (3, true) => ('-', true),
                    (4, true) => ('0', true),
                    _ => bail!("Invalid pental digit: {}", pental_digit),
                };

                Ok((format!("{}{}", snafu_digit, cumulative_snafu), next_carry))
            },
        )
        .map(|(snafu, carry)| {
            if carry {
                format!("{}{}", 1, snafu)
            } else {
                snafu
            }
        })
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_1_a() {
            assert_eq!(snafu_to_decimal("1").unwrap(), 1);
            assert_eq!(snafu_to_decimal("2").unwrap(), 2);
            assert_eq!(snafu_to_decimal("1=").unwrap(), 3);
            assert_eq!(snafu_to_decimal("1-").unwrap(), 4);
            assert_eq!(snafu_to_decimal("10").unwrap(), 5);
            assert_eq!(snafu_to_decimal("11").unwrap(), 6);
            assert_eq!(snafu_to_decimal("12").unwrap(), 7);
            assert_eq!(snafu_to_decimal("2=").unwrap(), 8);
            assert_eq!(snafu_to_decimal("2-").unwrap(), 9);
            assert_eq!(snafu_to_decimal("20").unwrap(), 10);
            assert_eq!(snafu_to_decimal("1=0").unwrap(), 15);
            assert_eq!(snafu_to_decimal("1-0").unwrap(), 20);
            assert_eq!(snafu_to_decimal("1=11-2").unwrap(), 2022);
            assert_eq!(snafu_to_decimal("1-0---0").unwrap(), 12345);
            assert_eq!(snafu_to_decimal("1121-1110-1=0").unwrap(), 314159265);

            assert_eq!(snafu_to_decimal("0").unwrap(), 0);
        }

        #[test]
        fn test_1_b() {
            assert!(snafu_to_decimal("").is_err());
            assert!(snafu_to_decimal("-").is_err());
            assert!(snafu_to_decimal("=").is_err());
            assert!(snafu_to_decimal("snafu").is_err());
        }

        #[test]
        fn test_1_c() {
            assert_eq!(decimal_to_snafu(1).unwrap(), "1");
            assert_eq!(decimal_to_snafu(2).unwrap(), "2");
            assert_eq!(decimal_to_snafu(3).unwrap(), "1=");
            assert_eq!(decimal_to_snafu(4).unwrap(), "1-");
            assert_eq!(decimal_to_snafu(5).unwrap(), "10");
            assert_eq!(decimal_to_snafu(6).unwrap(), "11");
            assert_eq!(decimal_to_snafu(7).unwrap(), "12");
            assert_eq!(decimal_to_snafu(8).unwrap(), "2=");
            assert_eq!(decimal_to_snafu(9).unwrap(), "2-");
            assert_eq!(decimal_to_snafu(10).unwrap(), "20");
            assert_eq!(decimal_to_snafu(15).unwrap(), "1=0");
            assert_eq!(decimal_to_snafu(20).unwrap(), "1-0");
            assert_eq!(decimal_to_snafu(2022).unwrap(), "1=11-2");
            assert_eq!(decimal_to_snafu(12345).unwrap(), "1-0---0");
            assert_eq!(decimal_to_snafu(314159265).unwrap(), "1121-1110-1=0");

            assert_eq!(decimal_to_snafu(0).unwrap(), "0");
        }

        #[test]
        fn example_1() {
            let input = r"1=-0-2
12111
2=0=
21
2=01
111
20012
112
1=-1=
1-12
12
1=
122";

            assert_eq!(part_1(input).unwrap(), "2=-1=0");
        }
    }
}
