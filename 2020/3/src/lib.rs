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

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let grid = Grid::from_str(input)?;

        Ok((1..grid.base_rows)
            .filter(|row| matches!(grid.element_at(&(*row, row * 3)), Some(Elements::Tree)))
            .count())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        // [(row_offset, col_offset)]
        let offsets = [(1, 1), (1, 3), (1, 5), (1, 7), (2, 1)];

        let grid = Grid::from_str(input)?;

        Ok(offsets
            .into_iter()
            .map(|(row_offset, col_offset)| {
                PosIter::new(&(0, 0), row_offset, col_offset)
                    .skip(1)
                    .take_while(|(row, _)| *row < grid.base_rows)
                    .filter(|pos| matches!(grid.element_at(pos), Some(Elements::Tree)))
                    .count()
            })
            .product())
    }

    /// (row, col)
    type Pos = (usize, usize);

    #[derive(Clone, Copy)]
    enum Elements {
        OpenSquare,
        Tree,
    }

    struct Grid {
        elements: Vec<Vec<Elements>>,
        base_rows: usize,
        base_cols: usize,
    }

    impl FromStr for Grid {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let elements = s
                .lines()
                .map(|line| {
                    line.chars()
                        .map(|ch| match ch {
                            '.' => Ok(Elements::OpenSquare),
                            '#' => Ok(Elements::Tree),
                            _ => Err(anyhow!("Invalid element: {}", ch)),
                        })
                        .collect::<Result<Vec<_>>>()
                })
                .collect::<Result<Vec<_>>>()?;

            let base_rows = elements.len();
            let base_cols = elements.first().map_or(0, Vec::len);

            if !elements.iter().all(|row| row.len() == base_cols) {
                bail!("Input is not a rectangle");
            }

            Ok(Self {
                elements,
                base_rows,
                base_cols,
            })
        }
    }

    impl Grid {
        fn element_at(&self, pos: &Pos) -> Option<Elements> {
            let &(row, col) = pos;

            if row >= self.base_rows {
                return None;
            }

            Some(self.elements[row][col % self.base_cols])
        }
    }

    /// Iterates over [Pos]s with a specific offset between elements.
    struct PosIter {
        pos: Pos,
        row_offset: usize,
        col_offset: usize,
    }

    impl Iterator for PosIter {
        type Item = Pos;

        fn next(&mut self) -> Option<Self::Item> {
            let output = Some(self.pos);

            self.pos = (self.pos.0 + self.row_offset, self.pos.1 + self.col_offset);

            output
        }
    }

    impl PosIter {
        fn new(base_pos: &Pos, row_offset: usize, col_offset: usize) -> Self {
            Self {
                pos: *base_pos,
                row_offset,
                col_offset,
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"..##.......
#...#...#..
.#....#..#.
..#.#...#.#
.#...##..#.
..#.##.....
.#.#.#....#
.#........#
#.##...#...
#...##....#
.#..#...#.#";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 7);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 336);
        }
    }
}
