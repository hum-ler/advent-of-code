use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{cmp, collections::HashSet, str::FromStr};

    use anyhow::{Context, Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        // The left-folds (affecting x-values) and up-folds (affecting y-values) are independent of
        // each other. In other words, the order of performing the folds does not matter.
        //
        // The fold axes are set up such that if the next axis is n, the prev axis is 2n + 1.

        let (dots, instructions) = parse_input_into_dots_and_instructions(input)?;

        let fold_axis = match instructions.first_fold {
            Fold::Left => instructions.left_fold_x_axis,
            Fold::Up => instructions.up_fold_y_axis,
        };

        Ok(dots
            .into_iter()
            .map(|dot| fold_dot(dot, instructions.first_fold, fold_axis, 1))
            .collect::<Result<HashSet<_>>>()?
            .len())
    }

    pub(super) fn part_2(input: &str) -> Result<String> {
        let (dots, instructions) = parse_input_into_dots_and_instructions(input)?;

        let dots = dots
            .into_iter()
            .map(|dot| {
                let dot = fold_dot(
                    dot,
                    Fold::Left,
                    instructions.left_fold_x_axis,
                    instructions.left_fold_count,
                )?;
                let dot = fold_dot(
                    dot,
                    Fold::Up,
                    instructions.up_fold_y_axis,
                    instructions.up_fold_count,
                )?;

                Ok(dot)
            })
            .collect::<Result<HashSet<_>>>()?;

        Ok(print_dots(&dots))
    }

    /// (x, y)
    type Dot = (u32, u32);

    #[derive(Clone, Copy)]
    enum Fold {
        Left,
        Up,
    }

    struct Instructions {
        first_fold: Fold,
        left_fold_x_axis: u32,
        left_fold_count: u32,
        up_fold_y_axis: u32,
        up_fold_count: u32,
    }

    impl FromStr for Instructions {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let mut first_fold: Option<Fold> = None;
            let mut left_fold_x_axis: Option<u32> = None;
            let mut left_fold_count = 0;
            let mut up_fold_y_axis: Option<u32> = None;
            let mut up_fold_count = 0;

            for line in s.lines() {
                if line.starts_with("fold along x=") {
                    first_fold = first_fold.or(Some(Fold::Left));

                    if left_fold_x_axis.is_none() {
                        let x = line
                            .strip_prefix("fold along x=")
                            .with_context(|| format!("Cannot extract x from input: {}", line))?
                            .parse()?;

                        left_fold_x_axis = Some(x);
                    }

                    left_fold_count += 1;
                } else if line.starts_with("fold along y=") {
                    first_fold = first_fold.or(Some(Fold::Up));

                    if up_fold_y_axis.is_none() {
                        let y = line
                            .strip_prefix("fold along y=")
                            .with_context(|| format!("Cannot extract y from input: {}", line))?
                            .parse()?;

                        up_fold_y_axis = Some(y);
                    }

                    up_fold_count += 1;
                } else {
                    bail!("Invalid instruction: {}", line);
                }
            }

            let first_fold =
                first_fold.ok_or_else(|| anyhow!("Cannot extract first fold direction"))?;
            let left_fold_x_axis =
                left_fold_x_axis.ok_or_else(|| anyhow!("Cannot extract left fold x-axis"))?;
            if left_fold_count == 0 {
                bail!("Invalid instructions (must contain at least 1 fold left");
            }
            let up_fold_y_axis =
                up_fold_y_axis.ok_or_else(|| anyhow!("Cannot extract right fold y-axis"))?;
            if up_fold_count == 0 {
                bail!("Invalid instructions (must contain at least 1 fold up");
            }

            Ok(Instructions {
                first_fold,
                left_fold_x_axis,
                left_fold_count,
                up_fold_y_axis,
                up_fold_count,
            })
        }
    }

    fn parse_input_into_dots_and_instructions(input: &str) -> Result<(Vec<Dot>, Instructions)> {
        let Some((dots, instructions)) = input.split_once("\n\n") else {
            bail!("Cannot split input into dots and instructions: {}", input);
        };

        let dots = dots
            .lines()
            .map(|line| {
                let Some((x, y)) = line.split_once(',') else {
                    bail!("Cannot split input into x and y: {}", line);
                };

                let x = x.parse()?;
                let y = y.parse()?;

                Ok((x, y))
            })
            .collect::<Result<Vec<_>>>()?;

        let instructions = instructions.parse()?;

        Ok((dots, instructions))
    }

    /// Calculates the dot pos after folding for a specific num of times in the given direction.
    fn fold_dot(dot: Dot, direction: Fold, fold_axis: u32, fold_count: u32) -> Result<Dot> {
        let (x, y) = dot;

        match direction {
            Fold::Left => Ok((fold_value(x, fold_axis, fold_count)?, y)),
            Fold::Up => Ok((x, fold_value(y, fold_axis, fold_count)?)),
        }
    }

    /// Calculates the pos value after folding for a specific num of times.
    fn fold_value(mut value: u32, mut fold_axis: u32, fold_count: u32) -> Result<u32> {
        for _ in 0..fold_count {
            value = if value < fold_axis {
                value
            } else {
                fold_axis
                    .checked_sub(fold_axis.abs_diff(value))
                    .context("value underflow when folding")?
            };

            fold_axis = fold_axis
                .checked_sub(1)
                .context("axis underflow when folding")?
                / 2;
        }

        Ok(value)
    }

    fn print_dots(dots: &HashSet<Dot>) -> String {
        let ((min_x, min_y), (max_x, max_y)) = bounding_box(dots);

        (min_y..=max_y)
            .flat_map(|y| {
                (min_x..=max_x)
                    .map(move |x| if dots.contains(&(x, y)) { '#' } else { '.' })
                    .chain(['\n'])
            })
            .collect()
    }

    fn bounding_box(dots: &HashSet<Dot>) -> (Dot, Dot) {
        dots.iter()
            .fold(((u32::MAX, u32::MAX), (u32::MIN, u32::MIN)), |acc, dot| {
                (
                    (cmp::min(acc.0.0, dot.0), cmp::min(acc.0.1, dot.1)),
                    (cmp::max(acc.1.0, dot.0), cmp::max(acc.1.1, dot.1)),
                )
            })
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"6,10
0,14
9,10
0,3
10,4
4,11
6,0
6,12
4,1
0,13
10,12
3,4
3,0
8,4
1,10
2,14
8,10
9,0

fold along y=7
fold along x=5";

            assert_eq!(part_1(input).unwrap(), 17);
        }
    }
}
