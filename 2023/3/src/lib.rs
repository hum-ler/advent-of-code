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

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let schematic = input.parse::<Schematic>()?;

        Ok(get_part_nums(&schematic)?
            .into_iter()
            .map(|part_num| part_num.value)
            .sum())
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let schematic = input.parse::<Schematic>()?;

        let part_nums = get_part_nums(&schematic)?;

        Ok(find_potential_gear_positions(&schematic)
            .into_iter()
            .filter_map(|pos| {
                let adjacent_part_nums = part_nums
                    .iter()
                    .filter(|part_num| part_num.is_adjacent(pos))
                    .collect::<Vec<_>>();

                (adjacent_part_nums.len() == 2)
                    .then(|| adjacent_part_nums[0].value * adjacent_part_nums[1].value)
            })
            .sum())
    }

    /// (row, col)
    type Pos = (usize, usize);

    /// (row, col_start, col_last)
    type NumPos = (usize, usize, usize);

    struct Schematic {
        chars: Vec<Vec<char>>,
        rows: usize,
        cols: usize,
    }

    impl std::str::FromStr for Schematic {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            if !s.is_ascii() {
                bail!("Input is not ASCII");
            }

            let chars = s
                .lines()
                .map(|line| line.chars().collect::<Vec<_>>())
                .collect::<Vec<_>>();

            let rows = chars.len();
            let cols = chars.first().map_or(0, Vec::len);
            if rows == 0 || cols == 0 {
                bail!("Input is empty");
            }

            if !chars.iter().all(|row| row.len() == cols) {
                bail!("Input is not rectangular");
            }

            Ok(Self { chars, rows, cols })
        }
    }

    fn get_part_nums(schematic: &Schematic) -> Result<Vec<PartNum>> {
        find_num_positions(schematic)
            .into_iter()
            .filter(|num_pos| is_part_num(*num_pos, schematic))
            .map(|num_pos| PartNum::try_new(num_pos, schematic))
            .collect()
    }

    /// Finds all [NumPos]s from the [Schematic].
    ///
    /// Not every NumPos is an actual part number.
    fn find_num_positions(schematic: &Schematic) -> Vec<NumPos> {
        let mut num_positions = Vec::new();

        for (row, chars) in schematic.chars.iter().enumerate() {
            let iter = chars.iter().enumerate();
            let mut acc_num_pos = None;

            for (col, ch) in iter {
                if ch.is_ascii_digit() {
                    acc_num_pos = acc_num_pos
                        .map(|(row, col_start, _)| (row, col_start, col))
                        .or(Some((row, col, col)));
                } else if let Some(num_pos) = acc_num_pos {
                    num_positions.push(num_pos);

                    acc_num_pos = None;
                }
            }

            if let Some(num_pos) = acc_num_pos {
                num_positions.push(num_pos);
            }
        }

        num_positions
    }

    fn is_part_num(num_pos: NumPos, schematic: &Schematic) -> bool {
        let (row, col_start, col_last) = num_pos;

        let row_start = row.saturating_sub(1);
        let row_end = if row + 1 < schematic.rows {
            row + 1
        } else {
            row
        };

        let col_start = col_start.saturating_sub(1);
        let col_last = if col_last + 1 < schematic.cols {
            col_last + 1
        } else {
            col_last
        };

        schematic
            .chars
            .iter()
            .take(row_end + 1)
            .skip(row_start)
            .any(|row| {
                row.iter()
                    .take(col_last + 1)
                    .skip(col_start)
                    .any(|ch| *ch != '.' && !ch.is_ascii_digit())
            })
    }

    struct PartNum {
        value: u32,
        num_pos: NumPos,
    }

    impl PartNum {
        fn try_new(num_pos: NumPos, schematic: &Schematic) -> Result<Self> {
            let (row, col_start, col_last) = num_pos;

            let value = (col_start..=col_last).try_fold(0, |acc, col| {
                let Some(digit) = schematic.chars[row][col].to_digit(10) else {
                    bail!(
                        "Cannot convert to char at ({}, {}) to digit: {}",
                        row,
                        col,
                        schematic.chars[row][col]
                    );
                };

                Ok(10 * acc + digit)
            })?;

            Ok(Self { value, num_pos })
        }

        /// Checks whether the given [Pos] is adjacent to this [PartNum].
        ///
        /// Return true if `pos` is directly or diagonally next to this PartNum.
        fn is_adjacent(&self, pos: Pos) -> bool {
            // Does not matter whether out of bound of the schematic or not.
            let row_range = self.num_pos.0.saturating_sub(1)..=self.num_pos.0 + 1;
            let col_range = self.num_pos.1.saturating_sub(1)..=self.num_pos.2 + 1;

            row_range.contains(&pos.0) && col_range.contains(&pos.1)
        }
    }

    /// Finds all [Pos]s in the [Schematic] that are '*'.
    fn find_potential_gear_positions(schematic: &Schematic) -> Vec<Pos> {
        schematic
            .chars
            .iter()
            .enumerate()
            .flat_map(|(row, chars)| {
                chars
                    .iter()
                    .enumerate()
                    .filter_map(move |(col, ch)| matches!(ch, '*').then_some((row, col)))
            })
            .collect()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "467..114..
...*......
..35..633.
......#...
617*......
.....+.58.
..592.....
......755.
...$.*....
.664.598..";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 4361);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 467835);
        }
    }
}
