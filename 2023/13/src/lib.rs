use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Context, Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let patterns = input
            .split_terminator("\n\n")
            .map(parse_pattern)
            .collect::<Result<Vec<_>>>()?;

        patterns
            .iter()
            .map(|pattern| find_reflection(pattern).map(|reflection| reflection.summary()))
            .sum::<Option<_>>()
            .context("Cannot find reflection in every pattern")
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let patterns = input
            .split_terminator("\n\n")
            .map(parse_pattern)
            .collect::<Result<Vec<_>>>()?;

        patterns
            .iter()
            .map(|pattern| {
                find_reflection_with_smudge(pattern).map(|reflection| reflection.summary())
            })
            .sum::<Option<_>>()
            .context("Cannot find reflection in every pattern")
    }

    /// {'.' => false, '#' => true}
    type Pattern = Vec<Vec<bool>>;

    fn parse_pattern(input: &str) -> Result<Pattern> {
        input
            .lines()
            .map(|line| {
                line.chars()
                    .map(|ch| match ch {
                        '.' => Ok(false),
                        '#' => Ok(true),
                        _ => Err(anyhow!("Invalid tile: {}", ch)),
                    })
                    .collect::<Result<Vec<_>>>()
            })
            .collect()
    }

    /// Represents a [Reflection] inside a [Pattern].
    #[derive(Eq, PartialEq)]
    enum Reflection {
        /// A vertical [Reflection] *after* the col.
        Vertical(usize),

        /// A horizontal [Reflection] *after* the row.
        Horizontal(usize),
    }

    impl Reflection {
        fn summary(&self) -> usize {
            match self {
                Self::Vertical(col) => col + 1,
                Self::Horizontal(row) => 100 * (row + 1),
            }
        }
    }

    fn find_reflection(pattern: &Pattern) -> Option<Reflection> {
        let rows = pattern.len();
        let cols = pattern.first().map_or(0, Vec::len);
        if rows < 2 || cols < 2 {
            return None;
        }

        if let Some(row) = (0..rows - 1).find(|row| is_horizontal_reflection(pattern, *row)) {
            return Some(Reflection::Horizontal(row));
        }

        if let Some(col) = (0..cols - 1).find(|col| is_vertical_reflection(pattern, *col)) {
            return Some(Reflection::Vertical(col));
        }

        None
    }

    /// Checks whether there is a [Reflection::Vertical] *after* the given index.
    fn is_vertical_reflection(pattern: &Pattern, after_index: usize) -> bool {
        pattern.iter().all(|row| is_reflection(row, after_index))
    }

    /// Checks whether there is a [Reflection::Horizontal] *after* the given index.
    fn is_horizontal_reflection(pattern: &Pattern, after_index: usize) -> bool {
        let cols = pattern.first().map_or(0, Vec::len);
        if cols == 0 {
            return false;
        }

        (0..cols).all(|col| {
            let Some(col) = copy_col(pattern, col) else {
                return false;
            };

            is_reflection(&col, after_index)
        })
    }

    /// Checks whether the position *after* the given index reflects the line of bools.
    fn is_reflection(line: &[bool], after_index: usize) -> bool {
        if after_index + 1 >= line.len() {
            return false;
        }

        line[..=after_index]
            .iter()
            .rev()
            .zip(&line[after_index + 1..])
            .all(|(a, b)| a == b)
    }

    /// Copies a column from the [Pattern].
    fn copy_col(pattern: &Pattern, col: usize) -> Option<Vec<bool>> {
        pattern.iter().map(|row| row.get(col).copied()).collect()
    }

    fn find_reflection_with_smudge(pattern: &Pattern) -> Option<Reflection> {
        let rows = pattern.len();
        let cols = pattern.first().map_or(0, Vec::len);
        if rows < 2 || cols < 2 {
            return None;
        }

        let orig_reflection = find_reflection(pattern)?;

        let mut pattern = pattern.to_owned();

        for row in 0..rows {
            for col in 0..cols {
                // Flip the smudge.
                pattern[row][col] = !pattern[row][col];

                if let Some(new_reflection) = all_reflections(&pattern)
                    .into_iter()
                    .find(|reflection| *reflection != orig_reflection)
                {
                    return Some(new_reflection);
                }

                // Undo the smudge.
                pattern[row][col] = !pattern[row][col];
            }
        }

        None
    }

    fn all_reflections(pattern: &Pattern) -> Vec<Reflection> {
        let rows = pattern.len();
        let cols = pattern.first().map_or(0, Vec::len);
        if rows < 2 || cols < 2 {
            return Vec::new();
        }

        let mut reflections = Vec::new();

        (0..rows - 1).for_each(|row| {
            if is_horizontal_reflection(pattern, row) {
                reflections.push(Reflection::Horizontal(row));
            }
        });

        (0..cols - 1).for_each(|col| {
            if is_vertical_reflection(pattern, col) {
                reflections.push(Reflection::Vertical(col));
            }
        });

        reflections
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "#.##..##.
..#.##.#.
##......#
##......#
..#.##.#.
..##..##.
#.#.##.#.

#...##..#
#....#..#
..##..###
#####.##.
#####.##.
..##..###
#....#..#";

        #[test]
        fn test_1_a() {
            let line = [false, false, true, false, true, true, false, true, false];

            assert!(is_reflection(&line, 0));
            assert!(!is_reflection(&line, 1));
            assert!(!is_reflection(&line, 2));
            assert!(!is_reflection(&line, 3));
            assert!(is_reflection(&line, 4));
            assert!(!is_reflection(&line, 5));
            assert!(!is_reflection(&line, 6));
            assert!(!is_reflection(&line, 7));
            assert!(!is_reflection(&line, 8));
            assert!(!is_reflection(&line, 9));
        }

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 405);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 400);
        }
    }
}
