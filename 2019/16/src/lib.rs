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
    use nalgebra::DMatrix;

    pub(super) fn part_1(input: &str) -> Result<String> {
        let mut digits = input_to_matrix(input)?;

        let patterns = pattern_to_matrix(digits.len());

        for _ in 0..100 {
            digits = &patterns * digits;
            digits.apply(|d| *d = d.abs() % 10);
        }

        Ok(digits.into_iter().take(8).map(|d| d.to_string()).collect())
    }

    pub(super) fn part_2(input: &str) -> Result<String> {
        // See https://www.reddit.com/r/adventofcode/comments/ebai4g/2019_day_16_solutions.
        //
        // Consider the pattern matrix for n = 7 and n = 8:
        //   /                       \  /                         \
        //   |  1  0 -1  0  1  0 -1  |  |  1  0 -1  0  1  0 -1  0 |
        //   |  0  1  1  0  0 -1 -1  |  |  0  1  1  0  0 -1 -1  0 |
        //   |  0  0  1  1  1  0  0  |  |  0  0  1  1  1  0  0  0 |
        //   |  0  0  0  1  1  1  1  |  |  0  0  0  1  1  1  1  0 |
        //   |  0  0  0  0  1  1  1  |  |  0  0  0  0  1  1  1  1 |
        //   |  0  0  0  0  0  1  1  |  |  0  0  0  0  0  1  1  1 |
        //   |  0  0  0  0  0  0  1  |  |  0  0  0  0  0  0  1  1 |
        //   \                       /  |  0  0  0  0  0  0  0  1 |
        //                              \                         /
        //
        // Notice how this is an triangular matrix with a 1-diagonal, and 0s in the lower triangle.
        // Furthermore, in the lower half rows, we have a leading line of 0s followed by all 1s.
        // This means that if the offset falls within the second half of the input:
        // (a) we can completely ignore any leading elements i.e. we can treat the input sequence as
        //     if it begins at the offset;
        // (b) the value of an element per iteration is the simple sum of itself and all trailing
        //     elements from the previous iteration (modulo 10).

        let Some(digits) = input
            .chars()
            .map(|ch| ch.to_digit(10).map(|d| d as usize))
            .collect::<Option<Vec<_>>>()
        else {
            bail!("Cannot convert input to digits: {}", input);
        };
        if digits.len() < 8 {
            bail!("Invalid input (too short): {}", input);
        }

        let skip = digits.iter().take(7).fold(0, |acc, d| acc * 10 + d);
        if skip + 8 >= 10000 * digits.len() {
            bail!("Offset ({}) is greater than number of elements", skip);
        }
        if skip + 1 < 10000 * digits.len() / 2 {
            bail!("Offset ({}) is not inside second half of input", skip);
        }

        // Generate the full digits.
        let mut digits = {
            let digits_len = digits.len();

            digits
                .into_iter()
                .cycle()
                .skip(skip)
                .take(10000 * digits_len - skip)
                .collect::<Vec<_>>()
        };

        for _ in 0..100 {
            let mut acc = 0; // sum of trailing elements % 10

            digits.iter_mut().rev().for_each(|digit| {
                acc = (acc + *digit) % 10;
                *digit = acc;
            });
        }

        Ok(digits.into_iter().take(8).map(|d| d.to_string()).collect())
    }

    fn pattern(index: usize) -> impl Iterator<Item = i32> {
        [0].repeat(index + 1)
            .into_iter()
            .chain([1].repeat(index + 1))
            .chain([0].repeat(index + 1))
            .chain([-1].repeat(index + 1))
            .cycle()
            .skip(1)
    }

    fn input_to_matrix(input: &str) -> Result<DMatrix<i32>> {
        let Some(digits) = input
            .chars()
            .map(|ch| ch.to_digit(10).map(|d| d as i32))
            .collect::<Option<Vec<_>>>()
        else {
            bail!("Cannot convert input to digits: {}", input);
        };
        if digits.len() < 8 {
            bail!("Invalid input (too short): {}", input);
        }

        Ok(DMatrix::from_fn(digits.len(), 1, |index, _| digits[index]))
    }

    fn pattern_to_matrix(size: usize) -> DMatrix<i32> {
        DMatrix::from_row_iterator(
            size,
            size,
            (0..size).flat_map(|row| pattern(row).take(size)),
        )
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(
                part_1("80871224585914546619083218645595").unwrap(),
                "24176176"
            );
            assert_eq!(
                part_1("19617804207202209144916044189917").unwrap(),
                "73745418"
            );
            assert_eq!(
                part_1("69317163492948606335995924319873").unwrap(),
                "52432133"
            );
        }

        #[test]
        fn example_2() {
            assert_eq!(
                part_2("03036732577212944063491565474664").unwrap(),
                "84462026"
            );
            assert_eq!(
                part_2("02935109699940807407585447034323").unwrap(),
                "78725270"
            );
            assert_eq!(
                part_2("03081770884921959731165446850517").unwrap(),
                "53553731"
            );
        }
    }
}
