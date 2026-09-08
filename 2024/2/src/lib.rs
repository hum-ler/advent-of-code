use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::num::ParseIntError;

    use anyhow::{Context, Ok, Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let reports = parse_input_into_reports(input)?;

        reports.into_iter().try_fold(0u32, |acc, report| {
            if is_safe(&report)? {
                acc.checked_add(1).context("acc overflow")
            } else {
                Ok(acc)
            }
        })
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let reports = parse_input_into_reports(input)?;

        reports.into_iter().try_fold(0u32, |acc, report| {
            if has_safe_variant(&report)? {
                acc.checked_add(1).context("acc overflow")
            } else {
                Ok(acc)
            }
        })
    }

    fn parse_input_into_reports(input: &str) -> Result<Vec<Vec<u32>>> {
        input
            .lines()
            .map(|line| {
                line.split_whitespace()
                    .map(str::parse)
                    .collect::<Result<Vec<_>, ParseIntError>>()
                    .map_err(|error| anyhow!(error))
            })
            .collect()
    }

    fn convert_report_to_deltas(report: &[u32]) -> Result<Vec<i32>> {
        if report.len() < 2 {
            bail!("Report too short (len: {})", report.len());
        }

        report
            .array_windows()
            .map(|[prev, next]| next.checked_signed_diff(*prev))
            .collect::<Option<Vec<_>>>()
            .context("Cannot convert from u32 to i32")
    }

    fn is_safe(report: &[u32]) -> Result<bool> {
        let deltas = convert_report_to_deltas(report)?;

        Ok((all_increasing(&deltas) || all_decreasing(&deltas)) && all_within_range(&deltas))
    }

    fn all_increasing(deltas: &[i32]) -> bool {
        deltas.iter().all(|delta| *delta > 0)
    }

    fn all_decreasing(deltas: &[i32]) -> bool {
        deltas.iter().all(|delta| *delta < 0)
    }

    fn all_within_range(deltas: &[i32]) -> bool {
        deltas.iter().all(|delta| (1..=3).contains(&delta.abs()))
    }

    fn has_safe_variant(report: &[u32]) -> Result<bool> {
        if is_safe(report)? {
            return Ok(true);
        }

        for index in 0..report.len() {
            let mut report = report.to_owned();
            report.remove(index);

            if is_safe(&report)? {
                return Ok(true);
            }
        }

        Ok(false)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "7 6 4 2 1
1 2 7 8 9
9 7 6 2 1
1 3 2 4 5
8 6 4 4 1
1 3 6 7 9";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 2);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 4);
        }
    }
}
