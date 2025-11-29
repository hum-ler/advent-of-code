use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::str::FromStr;

    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<u64> {
        let (nums, ops) = parse_input_into_simple_nums_and_ops(input)?;

        Ok(ops
            .into_iter()
            .enumerate()
            .map(|(col, op)| match op {
                Op::Sum => nums.iter().map(|row| row[col]).sum::<u64>(),
                Op::Product => nums.iter().map(|row| row[col]).product(),
            })
            .sum())
    }

    pub(super) fn part_2(input: &str) -> Result<u64> {
        let (nums, ops) = parse_input_into_cephalopod_nums_and_ops(input)?;

        Ok(ops
            .into_iter()
            .enumerate()
            .map(|(index, op)| match op {
                Op::Sum => nums[index].iter().sum::<u64>(),
                Op::Product => nums[index].iter().product(),
            })
            .sum())
    }

    enum Op {
        Sum,
        Product,
    }

    impl FromStr for Op {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            match s {
                "+" => Ok(Self::Sum),
                "*" => Ok(Self::Product),
                _ => Err(anyhow!("Invalid op: {}", s)),
            }
        }
    }

    impl TryFrom<char> for Op {
        type Error = anyhow::Error;

        fn try_from(value: char) -> std::result::Result<Self, Self::Error> {
            match value {
                '+' => Ok(Self::Sum),
                '*' => Ok(Self::Product),
                _ => Err(anyhow!("Invalid op: {}", value)),
            }
        }
    }

    fn parse_input_into_simple_nums_and_ops(input: &str) -> Result<(Vec<Vec<u64>>, Vec<Op>)> {
        let mut lines = input
            .lines()
            .map(|line| line.trim_start_matches('@').trim_end_matches('@').trim())
            .collect::<Vec<_>>();

        let Some(ops) = lines.pop() else {
            bail!("Cannot get ops line from input");
        };
        let ops = ops
            .split_whitespace()
            .map(str::parse::<Op>)
            .collect::<Result<Vec<_>>>()?;

        let nums = lines
            .into_iter()
            .map(|line| {
                line.split_whitespace()
                    .map(str::parse::<u64>)
                    .collect::<Result<Vec<_>, _>>()
            })
            .collect::<Result<Vec<_>, _>>()?;

        if nums.iter().any(|row| row.len() != ops.len()) {
            bail!("Input is not a rectangle");
        }

        Ok((nums, ops))
    }

    /// Converts the input into cephalopod nums and ops.
    ///
    /// Returns cephalopod nums as cols of cols of digits.
    fn parse_input_into_cephalopod_nums_and_ops(input: &str) -> Result<(Vec<Vec<u64>>, Vec<Op>)> {
        let mut chars = input
            .lines()
            .map(|line| {
                line.trim_start_matches('@')
                    .trim_end_matches('@')
                    .chars()
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();

        let Some(ops) = chars.pop() else {
            bail!("Cannot get ops line from input");
        };

        // Use the ops row to figure out the starting index of each col.
        let (ops, mut col_start_indices): (Vec<_>, Vec<_>) = ops
            .into_iter()
            .enumerate()
            .filter_map(|(index, ch)| {
                if let Ok(op) = Op::try_from(ch) {
                    Some((op, index))
                } else {
                    None
                }
            })
            .unzip();

        // col_start_indices ends with the start of the right-most col. Pad the rhs so that windows
        // (start of prev col to start of next col) will include that last col.
        let extended_len = chars.first().map_or(0, |row| row.len() + 1);
        col_start_indices.push(extended_len);

        // Create nums from vertical slices.
        let Some(nums) = col_start_indices
            .windows(2)
            .map(|window| {
                (window[0]..window[1] - 1)
                    .map(|index| chars_to_num(chars.iter().map(|row| row[index])))
                    .collect::<Option<Vec<_>>>()
            })
            .collect::<Option<Vec<_>>>()
        else {
            bail!("Cannot convert from chars to nums");
        };

        if nums.len() != ops.len() {
            bail!(
                "Mismatch of nums and ops len: {}, {}",
                nums.len(),
                ops.len()
            );
        }

        Ok((nums, ops))
    }

    /// Converts a string of chars into a num.
    ///
    /// Non-digit chars are ignored.
    fn chars_to_num(mut chars: impl Iterator<Item = char>) -> Option<u64> {
        chars.try_fold(0, |acc, ch| {
            if ch.is_ascii_digit() {
                ch.to_digit(10).map(|digit| acc * 10 + digit as u64)
            } else {
                Some(acc)
            }
        })
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        // Use '@'s to work around the editor's trim trailing whitespace.
        const INPUT: &str = r"@123 328  51 64 @
@ 45 64  387 23 @
@  6 98  215 314@
@*   +   *   +  @";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 4277556);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 3263827);
        }
    }
}
