use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

mod solution {
    use anyhow::{Context, Result, bail};

    pub(super) fn part_1(input: &str) -> Result<u64> {
        // See https://en.wikipedia.org/wiki/Triangular_number.

        let (row, col) = parse_input_into_pos(input)?;

        code_at_pos(row, col, 20151125)
            .with_context(|| format!("Cannot calculate code at ({}, {})", row, col))
    }

    fn parse_input_into_pos(input: &str) -> Result<(usize, usize)> {
        let Some((row, col)) = input
            .strip_suffix('.')
            .and_then(|s| s.split_once(", column "))
        else {
            bail!("Cannot split input into row and col: {}", input);
        };

        let Some((_, row)) = row.rsplit_once(" row ") else {
            bail!("Cannot extract row: {}", row);
        };

        let row = row.parse()?;
        let col = col.parse()?;

        Ok((row, col))
    }

    /// Converts a pos (row, col) to index.
    ///
    /// row, col, and index, all start from 1.
    fn pos_to_index(row: usize, col: usize) -> Option<usize> {
        // Triangular number: T_n = n * (n + 1) / 2
        //
        // Consider the sequence of triangular numbers: 1, 3, 6, 10, 15, ...
        //      1 2 3 4
        //    |---------
        //  1 | 1 3 6 10
        //  2 | 2 5 9
        //  3 | 4 8
        //  4 | 7
        // => triangular numbers occur at row 1.
        //
        // Consider the sequence of row + col: 2, 3, 3, 4, 4, 4, 5, 5, 5, 5, ...
        //      1 2 3 4
        //    |--------
        //  1 | 2 3 4 5
        //  2 | 3 4 5
        //  3 | 4 5
        //  4 | 5
        // => row + col - 1 gives us the bottom row of the triangle ending with T_n.
        //
        // Furthermore, row - 1 provides the negative offset from T_n.
        // => index = (row + col - 1) * (row + col) / 2 - row + 1

        if row == 0 || col == 0 {
            return None;
        }

        Some((row + col - 1) * (row + col) / 2 - row + 1)
    }

    /// Calculates the code at the given pos (row, col).
    ///
    /// row and col starts from 1.
    fn code_at_pos(row: usize, col: usize, seed: u64) -> Option<u64> {
        code_at(seed, pos_to_index(row, col)?)
    }

    /// Calculates the code at the given index.
    ///
    /// index starts from 1.
    fn code_at(seed: u64, index: usize) -> Option<u64> {
        if index == 0 {
            return None;
        }

        let mut number = seed;

        for _ in 1..index {
            number = (number * 252533) % 33554393;
        }

        Some(number)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(pos_to_index(4, 2).unwrap(), 12);
            assert_eq!(pos_to_index(1, 5).unwrap(), 15);
        }
    }
}
