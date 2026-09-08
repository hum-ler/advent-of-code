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

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let word_search = input.parse::<WordSearch>()?;

        Ok(count_xmas(&word_search))
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let word_search = input.parse::<WordSearch>()?;

        Ok(count_x_mas(&word_search))
    }

    struct WordSearch {
        grid: Vec<Vec<char>>,
        size: usize,
    }

    impl std::str::FromStr for WordSearch {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let grid = s
                .lines()
                .map(|line| line.chars().collect::<Vec<_>>())
                .collect::<Vec<_>>();

            let size = grid.len();
            if size < 4 {
                bail!("Invalid input size: {}", size);
            }

            if !grid.iter().all(|row| row.len() == size) {
                bail!("Input is not square");
            }

            Ok(Self { grid, size })
        }
    }

    fn count_xmas(word_search: &WordSearch) -> usize {
        count_xmas_n(word_search)
            + count_xmas_ne(word_search)
            + count_xmas_e(word_search)
            + count_xmas_se(word_search)
            + count_xmas_s(word_search)
            + count_xmas_sw(word_search)
            + count_xmas_w(word_search)
            + count_xmas_nw(word_search)
    }

    fn count_xmas_n(word_search: &WordSearch) -> usize {
        (3..word_search.size)
            .map(|row| {
                (0..word_search.size)
                    .filter(|&col| {
                        word_search.grid[row][col] == 'X'
                            && word_search.grid[row - 1][col] == 'M'
                            && word_search.grid[row - 2][col] == 'A'
                            && word_search.grid[row - 3][col] == 'S'
                    })
                    .count()
            })
            .sum()
    }

    fn count_xmas_ne(word_search: &WordSearch) -> usize {
        (3..word_search.size)
            .map(|row| {
                (0..word_search.size - 3)
                    .filter(|&col| {
                        word_search.grid[row][col] == 'X'
                            && word_search.grid[row - 1][col + 1] == 'M'
                            && word_search.grid[row - 2][col + 2] == 'A'
                            && word_search.grid[row - 3][col + 3] == 'S'
                    })
                    .count()
            })
            .sum()
    }

    fn count_xmas_e(word_search: &WordSearch) -> usize {
        (0..word_search.size)
            .map(|row| {
                (0..word_search.size - 3)
                    .filter(|&col| {
                        word_search.grid[row][col] == 'X'
                            && word_search.grid[row][col + 1] == 'M'
                            && word_search.grid[row][col + 2] == 'A'
                            && word_search.grid[row][col + 3] == 'S'
                    })
                    .count()
            })
            .sum()
    }

    fn count_xmas_se(word_search: &WordSearch) -> usize {
        (0..word_search.size - 3)
            .map(|row| {
                (0..word_search.size - 3)
                    .filter(|&col| {
                        word_search.grid[row][col] == 'X'
                            && word_search.grid[row + 1][col + 1] == 'M'
                            && word_search.grid[row + 2][col + 2] == 'A'
                            && word_search.grid[row + 3][col + 3] == 'S'
                    })
                    .count()
            })
            .sum()
    }

    fn count_xmas_s(word_search: &WordSearch) -> usize {
        (0..word_search.size - 3)
            .map(|row| {
                (0..word_search.size)
                    .filter(|&col| {
                        word_search.grid[row][col] == 'X'
                            && word_search.grid[row + 1][col] == 'M'
                            && word_search.grid[row + 2][col] == 'A'
                            && word_search.grid[row + 3][col] == 'S'
                    })
                    .count()
            })
            .sum()
    }

    fn count_xmas_sw(word_search: &WordSearch) -> usize {
        (0..word_search.size - 3)
            .map(|row| {
                (3..word_search.size)
                    .filter(|&col| {
                        word_search.grid[row][col] == 'X'
                            && word_search.grid[row + 1][col - 1] == 'M'
                            && word_search.grid[row + 2][col - 2] == 'A'
                            && word_search.grid[row + 3][col - 3] == 'S'
                    })
                    .count()
            })
            .sum()
    }

    fn count_xmas_w(word_search: &WordSearch) -> usize {
        (0..word_search.size)
            .map(|row| {
                (3..word_search.size)
                    .filter(|&col| {
                        word_search.grid[row][col] == 'X'
                            && word_search.grid[row][col - 1] == 'M'
                            && word_search.grid[row][col - 2] == 'A'
                            && word_search.grid[row][col - 3] == 'S'
                    })
                    .count()
            })
            .sum()
    }

    fn count_xmas_nw(word_search: &WordSearch) -> usize {
        (3..word_search.size)
            .map(|row| {
                (3..word_search.size)
                    .filter(|&col| {
                        word_search.grid[row][col] == 'X'
                            && word_search.grid[row - 1][col - 1] == 'M'
                            && word_search.grid[row - 2][col - 2] == 'A'
                            && word_search.grid[row - 3][col - 3] == 'S'
                    })
                    .count()
            })
            .sum()
    }

    fn count_x_mas(word_search: &WordSearch) -> usize {
        (1..word_search.size - 1)
            .map(|row| {
                (1..word_search.size - 1)
                    .filter(|&col| {
                        word_search.grid[row][col] == 'A'
                            && ((word_search.grid[row - 1][col - 1] == 'M'
                                && word_search.grid[row + 1][col + 1] == 'S')
                                || (word_search.grid[row - 1][col - 1] == 'S'
                                    && word_search.grid[row + 1][col + 1] == 'M'))
                            && ((word_search.grid[row - 1][col + 1] == 'M'
                                && word_search.grid[row + 1][col - 1] == 'S')
                                || (word_search.grid[row - 1][col + 1] == 'S'
                                    && word_search.grid[row + 1][col - 1] == 'M'))
                    })
                    .count()
            })
            .sum()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "MMMSXXMASM
MSAMXMSMSA
AMXSXMAAMM
MSAMASMSMX
XMASAMXAMM
XXAMMXXAMA
SMSMSASXSS
SAXAMASAAA
MAMMMXMMMM
MXMXAXMASX";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 18);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 9);
        }
    }
}
