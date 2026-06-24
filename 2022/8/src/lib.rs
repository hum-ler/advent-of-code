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

    use anyhow::{Context, Result, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let grid = input.parse::<Grid>()?;

        Ok(grid.count_visible_trees())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let grid = input.parse::<Grid>()?;

        grid.max_scenic_score()
            .context("Cannot get max scenic score")
    }

    /// (row, col)
    type Pos = (usize, usize);

    struct Grid {
        trees_row_major: Vec<u8>,
        rows: usize,
        cols: usize,
    }

    impl FromStr for Grid {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let rows = s.lines().count();
            let Some(cols) = s.lines().next().map(|row| row.chars().count()) else {
                bail!("Cannot count trees in first row");
            };

            // Don't allow anything smaller than 3x3.
            if rows < 3 || cols < 3 {
                bail!("Grid must be at least 3x3");
            }

            let Some(trees_row_major) = s
                .replace("\n", "")
                .chars()
                .map(|ch| ch.to_digit(10).map(|digit| digit as u8))
                .collect::<Option<Vec<_>>>()
            else {
                bail!("Cannot convert all digits to trees");
            };

            Ok(Self {
                trees_row_major,
                rows,
                cols,
            })
        }
    }

    impl Grid {
        fn row_iter(&self, row: usize) -> impl Iterator<Item = &u8> {
            self.trees_row_major
                .iter()
                .skip(self.rows * row)
                .take(self.cols)
        }

        fn col_iter(&self, col: usize) -> impl Iterator<Item = &u8> {
            self.trees_row_major.iter().skip(col).step_by(self.rows)
        }

        fn height_at(&self, pos: Pos) -> Option<u8> {
            let (row, col) = pos;

            if row >= self.rows || col >= self.cols {
                None
            } else {
                Some(self.trees_row_major[row * self.cols + col])
            }
        }

        fn is_visible(&self, pos: Pos) -> Option<bool> {
            // Note that self.rows >= 3 && self.cols >= 3.

            let (row, col) = pos;

            if row >= self.rows || col >= self.cols {
                return None;
            }

            if row == 0 || row == self.rows - 1 || col == 0 || col == self.cols - 1 {
                return Some(true);
            }

            // We are left with:
            // - 0 < row < self.rows - 1
            // - 0 < col < self.cols - 1

            let height = self.height_at(pos)?;

            Some(
                // N
                self.col_iter(col).take(row).all(|tree| *tree < height)

                    // E
                    || self.row_iter(row).skip(col + 1).all(|tree| *tree < height)

                    // S
                    || self.col_iter(col).skip(row + 1).all(|tree| *tree < height)

                    // W
                    || self.row_iter(row).take(col).all(|tree| *tree < height),
            )
        }

        fn count_visible_trees(&self) -> usize {
            (0..self.rows)
                .map(|row| {
                    (0..self.cols)
                        .filter(|col| self.is_visible((row, *col)).expect("Pos out of bound"))
                        .count()
                })
                .sum()
        }

        fn scenic_score(&self, pos: Pos) -> Option<usize> {
            // Note that self.rows >= 3 && self.cols >= 3.

            let (row, col) = pos;

            if row >= self.rows || col >= self.cols {
                return None;
            }

            if row == 0 || row == self.rows - 1 || col == 0 || col == self.cols - 1 {
                return Some(0);
            }

            // We are left with:
            // - 0 < row < self.rows - 1
            // - 0 < col < self.cols - 1

            let height = self.height_at(pos)?;

            // [N, E, S, W]
            let mut directional_scenic_scores = [0; 4];

            // N
            directional_scenic_scores[0] = self
                .col_iter(col)
                .take(row)
                // Once you are blocked, reset to 1 (the blocking tree itself).
                .fold(0, |acc, tree| if *tree < height { acc + 1 } else { 1 });

            // E
            directional_scenic_scores[1] = self
                .row_iter(row)
                .skip(col + 1)
                .take_while(|&tree| *tree < height)
                .count();

            // If the score is already every tree in the row, there is no blocking tree. Otherwise,
            // add the blocking tree itself.
            if directional_scenic_scores[1] != self.cols - col - 1 {
                directional_scenic_scores[1] += 1;
            }

            // S
            directional_scenic_scores[2] = self
                .col_iter(col)
                .skip(row + 1)
                .take_while(|&tree| *tree < height)
                .count();

            // If the score is already every tree in the col, there is no blocking tree. Otherwise,
            // add the blocking tree itself.
            if directional_scenic_scores[2] != self.rows - row - 1 {
                directional_scenic_scores[2] += 1;
            }

            // W
            directional_scenic_scores[3] = self
                .row_iter(row)
                .take(col)
                // Once you are blocked, reset to 1 (the blocking tree itself).
                .fold(0, |acc, tree| if *tree < height { acc + 1 } else { 1 });

            Some(directional_scenic_scores.into_iter().product())
        }

        fn max_scenic_score(&self) -> Option<usize> {
            (0..self.rows)
                .flat_map(move |row| {
                    (0..self.cols)
                        .map(move |col| self.scenic_score((row, col)).expect("Pos out of bound"))
                })
                .max()
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"30373
25512
65332
33549
35390";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 21);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 8);
        }
    }
}
