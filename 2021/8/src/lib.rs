use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::HashSet;

    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        // +-------------------+---+---+---+---+---+---+---+---+---+---+
        // | digit             | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 |
        // +-------------------+---+---+---+---+---+---+---+---+---+---+
        // | rendered segments | 6 | 2 | 5 | 5 | 4 | 5 | 6 | 3 | 7 | 6 |
        // +-------------------+---+---+---+---+---+---+---+---+---+---+
        //
        // We use a bit field to represent the signal:
        // - a = 1
        // - b = 2
        // - c = 4
        // - d = 8
        // - e = 16
        // - f = 32
        // - g = 64

        let entries = input
            .lines()
            .map(parse_entry_into_signal_patterns_and_output_digits)
            .collect::<Result<Vec<_>>>()?;

        Ok(entries
            .into_iter()
            .map(|(_, output_digits)| {
                output_digits
                    .into_iter()
                    .filter(|pattern| matches!(pattern.count_ones(), 2 | 3 | 4 | 7))
                    .count()
            })
            .sum())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let entries = input
            .lines()
            .map(parse_entry_into_signal_patterns_and_output_digits)
            .collect::<Result<Vec<_>>>()?;

        entries
            .into_iter()
            .map(|(signal_patterns, output_digits)| {
                let Some(wires) = map_wires(signal_patterns) else {
                    bail!("Cannot map wires for every signal pattern");
                };

                deciper_output_digits(wires, output_digits)
                    .ok_or_else(|| anyhow!("Cannot map every output digit to wires"))
            })
            .sum()
    }

    type SignalPattern = u8;

    fn parse_input_into_signal_pattern(input: &str) -> Result<SignalPattern> {
        input.chars().try_fold(0, |acc, ch| match ch {
            'a' => Ok(acc | 1),
            'b' => Ok(acc | 2),
            'c' => Ok(acc | 4),
            'd' => Ok(acc | 8),
            'e' => Ok(acc | 16),
            'f' => Ok(acc | 32),
            'g' => Ok(acc | 64),
            _ => Err(anyhow!("Invalid segment: {}", ch)),
        })
    }

    fn parse_entry_into_signal_patterns_and_output_digits(
        entry: &str,
    ) -> Result<([SignalPattern; 10], [SignalPattern; 4])> {
        let Some((signal_patterns, output_digits)) = entry.split_once(" | ") else {
            bail!(
                "Cannot split input into signal patterns and output digits: {}",
                entry
            );
        };

        let signal_patterns = signal_patterns
            .split_whitespace()
            .map(parse_input_into_signal_pattern)
            .collect::<Result<Vec<_>>>()?;
        let signal_patterns = signal_patterns
            .try_into()
            .map_err(|v| anyhow!("Cannot convert Vec to array: {:?}", v))?;

        let output_digits = output_digits
            .split_whitespace()
            .map(parse_input_into_signal_pattern)
            .collect::<Result<Vec<_>>>()?;
        let output_digits = output_digits
            .try_into()
            .map_err(|v| anyhow!("Cannot convert Vec to array: {:?}", v))?;

        Ok((signal_patterns, output_digits))
    }

    /// Maps signal patterns to the digits they represent.
    ///
    /// Returns the patterns in digit-order.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// if let Some(wires) = map_wires(signal_patterns) {
    ///     // The signal pattern that represents the digit '2'.
    ///     println!("'2' is represented by bit field: {}", wires[2]);
    ///     assert_eq!(wires[2].count_ones(), 5);
    /// }
    /// ```
    fn map_wires(signal_patterns: [SignalPattern; 10]) -> Option<[SignalPattern; 10]> {
        // We construct some additional patterns to help us with matching:
        // - 'L' (corner pattern) = '4' - '1';
        // - '|' (pipe pattern) = '8' - '3'.
        //
        // Find each digit in the following order:
        // - '1' -- 2 segments;
        // - '7' -- 3 segments;
        // - '4' -- 4 segments;
        // - '8' -- 7 segments;
        // - '3' -- 5 segments and match '1' but don't match 'L';
        // - '5' -- 5 segments and match 'L' but don't match '1';
        // - '2' -- 5 segments and don't match both '1' and 'L';
        // - '0' -- 6 segments and match both '1' and '|';
        // - '6' -- 6 segments and match '|' but don't match '1';
        // - '9' -- 6 segments and match '1' but don't match '|'.

        // Helper functions

        // Counts the num of segments.
        let segments = |pattern: SignalPattern| -> u32 { pattern.count_ones() };

        // Checks whether pattern contains every segment in other.
        let contains =
            |pattern: SignalPattern, other: SignalPattern| -> bool { pattern & other == other };

        // Substracts the segments in other from pattern. Assumes that pattern contains every
        // segment present in other.
        let sub =
            |pattern: SignalPattern, other: SignalPattern| -> SignalPattern { pattern ^ other };

        let mut wires = [0; 10];

        // Uniq lens

        wires[1] = *signal_patterns
            .iter()
            .find(|&pattern| segments(*pattern) == 2)?;
        wires[7] = *signal_patterns
            .iter()
            .find(|&pattern| segments(*pattern) == 3)?;
        wires[4] = *signal_patterns
            .iter()
            .find(|&pattern| segments(*pattern) == 4)?;
        wires[8] = *signal_patterns
            .iter()
            .find(|&pattern| segments(*pattern) == 7)?;

        // Len 5 ('1' and '4' must be discovered by this point)

        let corner_pattern = sub(wires[4], wires[1]);
        wires[3] = *signal_patterns.iter().find(|&pattern| {
            segments(*pattern) == 5
                && contains(*pattern, wires[1])
                && !contains(*pattern, corner_pattern)
        })?;
        wires[5] = *signal_patterns.iter().find(|&pattern| {
            segments(*pattern) == 5
                && contains(*pattern, corner_pattern)
                && !contains(*pattern, wires[1])
        })?;
        wires[2] = *signal_patterns.iter().find(|&pattern| {
            segments(*pattern) == 5
                && !contains(*pattern, wires[1])
                && !contains(*pattern, corner_pattern)
        })?;

        // Len 6 ('3' and '8' must be discovered by this point)

        let pipe_pattern = sub(wires[8], wires[3]);
        wires[0] = *signal_patterns.iter().find(|&pattern| {
            segments(*pattern) == 6
                && contains(*pattern, wires[1])
                && contains(*pattern, pipe_pattern)
        })?;
        wires[6] = *signal_patterns.iter().find(|&pattern| {
            segments(*pattern) == 6
                && contains(*pattern, pipe_pattern)
                && !contains(*pattern, wires[1])
        })?;
        wires[9] = *signal_patterns.iter().find(|&pattern| {
            segments(*pattern) == 6
                && contains(*pattern, wires[1])
                && !contains(*pattern, pipe_pattern)
        })?;

        // Check whether all digits are unique.
        if wires.iter().collect::<HashSet<_>>().len() != wires.len() {
            return None;
        }

        Some(wires)
    }

    /// Converts the given output digits into the actual 4-digit num.
    fn deciper_output_digits(
        wires: [SignalPattern; 10],
        output_digits: [SignalPattern; 4],
    ) -> Option<usize> {
        output_digits.iter().try_fold(0, |acc, segments| {
            Some(acc * 10 + wires.iter().position(|digit| segments == digit)?)
        })
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"be cfbegad cbdgef fgaecd cgeb fdcge agebfd fecdb fabcd edb | fdgacbe cefdb cefbgd gcbe
edbfga begcd cbg gc gcadebf fbgde acbgfd abcde gfcbed gfec | fcgedb cgb dgebacf gc
fgaebd cg bdaec gdafb agbcfd gdcbef bgcad gfac gcb cdgabef | cg cg fdcagb cbg
fbegcd cbd adcefb dageb afcb bc aefdc ecdab fgdeca fcdbega | efabcd cedba gadfec cb
aecbfdg fbg gf bafeg dbefa fcge gcbea fcaegb dgceab fcbdga | gecf egdcabf bgf bfgea
fgeab ca afcebg bdacfeg cfaedg gcfdb baec bfadeg bafgc acf | gebdcfa ecba ca fadegcb
dbcfg fgd bdegcaf fgec aegbdf ecdfab fbedc dacgb gdcebf gf | cefg dcbef fcge gbcadfe
bdfegc cbegaf gecbf dfcage bdacg ed bedf ced adcbefg gebcd | ed bcgafe cdgba cbgef
egadfb cdbfeg cegd fecab cgb gbdefca cg fgcdab egfdb bfceg | gbdfcae bgc cg cgb
gcafb gcf dcaebfg ecagb gf abcdeg gaef cafbge fdbac fegbdc | fgae cfgab fg bagce";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 26);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 61229);
        }
    }
}
