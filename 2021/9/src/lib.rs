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

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let (area, rows, cols) = parse_input_into_area_rows_and_cols(input)?;

        Ok(low_points(&area, rows, cols)
            .into_iter()
            .map(|location| area[location.0][location.1] + 1)
            .sum())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let (area, rows, cols) = parse_input_into_area_rows_and_cols(input)?;

        let mut basin_sizes = low_points(&area, rows, cols)
            .into_iter()
            .map(|location| basin_size(location, &area, rows, cols))
            .collect::<Vec<_>>();
        basin_sizes.sort_unstable_by(|a, b| b.cmp(a));

        Ok(basin_sizes.into_iter().take(3).product())
    }

    /// (row, col)
    type Location = (usize, usize);

    fn parse_input_into_area_rows_and_cols(input: &str) -> Result<(Vec<Vec<u32>>, usize, usize)> {
        let area = input
            .lines()
            .map(|line| {
                line.chars()
                    .map(|ch| ch.to_digit(10))
                    .collect::<Option<Vec<_>>>()
                    .ok_or_else(|| anyhow!("Cannot convert all chars to digits"))
            })
            .collect::<Result<Vec<_>>>()?;

        let rows = area.len();
        let Some(cols) = area.first().map(Vec::len) else {
            bail!("Cannot find len of first row");
        };
        if !area.iter().all(|row| row.len() == cols) {
            bail!("Area is not a rectangle");
        }

        Ok((area, rows, cols))
    }

    fn neighbours(location: Location, rows: usize, cols: usize) -> Vec<Location> {
        let mut neighbours = Vec::new();

        if rows < 2 || cols < 2 {
            // Don't support single row or col.
            return neighbours;
        }

        let (row, col) = location;
        if row >= rows || col >= cols {
            return neighbours;
        }

        if row > 0 {
            neighbours.push((row - 1, col));
        }
        if col < cols - 1 {
            neighbours.push((row, col + 1));
        }
        if row < rows - 1 {
            neighbours.push((row + 1, col));
        }
        if col > 0 {
            neighbours.push((row, col - 1));
        }

        neighbours
    }

    fn low_points(area: &[Vec<u32>], rows: usize, cols: usize) -> Vec<Location> {
        if rows < 2 || cols < 2 {
            // Don't support single row or col.
            return Vec::new();
        }

        area.iter()
            .enumerate()
            .flat_map(|(row, depths)| {
                depths.iter().enumerate().filter_map(move |(col, depth)| {
                    neighbours((row, col), rows, cols)
                        .into_iter()
                        .all(|location| *depth < area[location.0][location.1])
                        .then_some((row, col))
                })
            })
            .collect()
    }

    fn basin_size(low_point: Location, area: &[Vec<u32>], rows: usize, cols: usize) -> usize {
        let mut basin_size = 0;
        let mut processed_locations = HashSet::new();
        let mut process_queue = vec![low_point];

        while let Some(location) = process_queue.pop() {
            if !processed_locations.insert(location) {
                continue;
            }

            basin_size += 1;

            let mut neighbours = neighbours(location, rows, cols);
            neighbours.retain(|location| {
                !processed_locations.contains(location) && area[location.0][location.1] != 9
            });

            process_queue.extend(neighbours);
        }

        basin_size
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"2199943210
3987894921
9856789892
8767896789
9899965678";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 15);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 1134);
        }
    }
}
