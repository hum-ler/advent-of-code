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
    use itertools::Itertools;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        expand_and_sum_manhattan_distances(input, 1)
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        expand_and_sum_manhattan_distances(input, 999999)
    }

    fn expand_and_sum_manhattan_distances(input: &str, n: usize) -> Result<usize> {
        let universe = input.parse::<Universe>()?;

        Ok(expand_universe(&universe, n)
            .into_iter()
            .array_combinations()
            .map(|[galaxy, other]| manhattan_distance(galaxy, other))
            .sum())
    }

    /// (row, col)
    type Pos = (usize, usize);

    struct Universe {
        galaxies: HashSet<Pos>,
        rows: usize,
        cols: usize,
    }

    impl std::str::FromStr for Universe {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            if !s.is_ascii() {
                bail!("Input is not ASCII");
            }

            let lines = s.lines().collect::<Vec<_>>();
            let rows = lines.len();
            let cols = lines.first().map_or(0, |line| line.len());
            if rows == 0 || cols == 0 {
                bail!("Input is empty");
            }
            if !lines.iter().all(|line| line.len() == cols) {
                bail!("Input is not rectangular");
            }

            let galaxies = lines
                .into_iter()
                .enumerate()
                .flat_map(|(row, line)| {
                    line.char_indices().filter_map(move |(col, ch)| match ch {
                        '#' => Some(Ok((row, col))),
                        '.' => None,
                        _ => Some(Err(anyhow!("Invalid tile: {}", ch))),
                    })
                })
                .collect::<Result<HashSet<_>>>()?;

            Ok(Self {
                galaxies,
                rows,
                cols,
            })
        }
    }

    fn find_empty_rows(universe: &Universe) -> Vec<usize> {
        (0..universe.rows)
            .filter(|row| {
                universe
                    .galaxies
                    .iter()
                    .all(|(galaxy_row, _)| galaxy_row != row)
            })
            .collect()
    }

    fn find_empty_cols(universe: &Universe) -> Vec<usize> {
        (0..universe.cols)
            .filter(|col| {
                universe
                    .galaxies
                    .iter()
                    .all(|(_, galaxy_col)| galaxy_col != col)
            })
            .collect()
    }

    /// Expands the given [Universe] by padding each empty row or col by an *additional (not
    /// replacement!)* `n`.
    ///
    /// Returns the set of galaxies in their new coordinates.
    fn expand_universe(universe: &Universe, n: usize) -> HashSet<Pos> {
        let empty_cols = find_empty_cols(universe);
        let empty_rows = find_empty_rows(universe);

        universe
            .galaxies
            .iter()
            .map(|(row, col)| {
                let prior_empty_rows = empty_rows
                    .iter()
                    .take_while(|&empty_row| empty_row < row)
                    .count();
                let prior_empty_cols = empty_cols
                    .iter()
                    .take_while(|&empty_col| empty_col < col)
                    .count();

                (row + prior_empty_rows * n, col + prior_empty_cols * n)
            })
            .collect()
    }

    fn manhattan_distance(galaxy: Pos, other: Pos) -> usize {
        other.0.abs_diff(galaxy.0) + other.1.abs_diff(galaxy.1)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "...#......
.......#..
#.........
..........
......#...
.#........
.........#
..........
.......#..
#...#.....";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 374);
        }

        #[test]
        fn example_2() {
            assert_eq!(expand_and_sum_manhattan_distances(INPUT, 9).unwrap(), 1030);
            assert_eq!(expand_and_sum_manhattan_distances(INPUT, 99).unwrap(), 8410);
        }
    }
}
