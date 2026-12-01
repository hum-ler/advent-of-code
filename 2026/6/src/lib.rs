use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::{HashMap, HashSet};

    use anyhow::{Result, bail};
    use nalgebra::{Matrix2, Point2, matrix, point};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let connections = parse_input_into_connections(input)?;

        let grid = construct_grid(&connections)?;

        let centre = grid.len() / 2;

        Ok(grid[centre][centre])
    }

    pub(super) fn part_2(input: &str) -> Result<String> {
        // See https://en.wikipedia.org/wiki/Dihedral_group_of_order_8.

        find_coords(input, point![47, 30], point![29, 59], point![56, 35], 2026)
    }

    fn parse_input_into_connections(input: &str) -> Result<HashMap<u32, HashSet<u32>>> {
        let mut connections: HashMap<u32, HashSet<u32>> = Default::default();

        for line in input.lines() {
            let Some((id, other_ids)) = line.split_once('-') else {
                bail!("Cannot split input into ID and other IDs: {}", line);
            };

            let id = id.parse()?;

            let other_ids = other_ids
                .split_terminator(',')
                .map(str::parse::<u32>)
                .collect::<Result<Vec<_>, _>>()?;

            for other_id in other_ids {
                connections.entry(id).or_default().insert(other_id);
                connections.entry(other_id).or_default().insert(id);
            }
        }

        Ok(connections)
    }

    fn construct_grid(connections: &HashMap<u32, HashSet<u32>>) -> Result<Vec<Vec<u32>>> {
        // Using 0 to init the grid.
        if connections.contains_key(&0) {
            bail!("Unsupported ID: 0");
        }

        let size = connections.len().isqrt();
        if size < 3 {
            bail!("Grid is too small");
        }
        if size & 1 == 0 {
            bail!("Grid does not have a centre");
        }
        if size.pow(2) != connections.len() {
            bail!("Connections is not square");
        }

        let mut corners = connections
            .iter()
            .filter_map(|(k, v)| (v.len() == 2).then_some(*k))
            .collect::<HashSet<_>>();
        if corners.len() != 4 {
            bail!("Expected 4 corner lights, found {}", corners.len());
        }

        let mut edges = connections
            .iter()
            .filter_map(|(k, v)| (v.len() == 3).then_some(*k))
            .collect::<HashSet<_>>();
        if edges.len() != (size - 2) * 4 {
            bail!(
                "Expected {} edge lights, found {}",
                (size - 2) * 4,
                edges.len()
            );
        }

        let mut inners = connections
            .keys()
            .filter(|k| !corners.contains(k) && !edges.contains(k))
            .copied()
            .collect::<HashSet<_>>();

        let mut grid = vec![vec![0; size]; size];

        // Top left
        if let Some(&top_left) = corners.iter().next() {
            grid[0][0] = top_left;
            corners.remove(&top_left);
        } else {
            bail!("Cannot pick top left corner");
        }

        // Top row
        for col in 1..size - 1 {
            if let Some(&edge) = edges
                .iter()
                .find(|edge| connections[edge].contains(&grid[0][col - 1]))
            {
                grid[0][col] = edge;
                edges.remove(&edge);
            } else {
                bail!("Cannot find connecting edge");
            }
        }

        // Top right
        if let Some(&top_right) = corners
            .iter()
            .find(|corner| connections[corner].contains(&grid[0][size - 2]))
        {
            grid[0][size - 1] = top_right;
            corners.remove(&top_right);
        } else {
            bail!("Cannot find top right corner");
        }

        // Left col
        for row in 1..size - 1 {
            if let Some(&edge) = edges
                .iter()
                .find(|edge| connections[edge].contains(&grid[row - 1][0]))
            {
                grid[row][0] = edge;
                edges.remove(&edge);
            } else {
                bail!("Cannot find connecting edge");
            }
        }

        // Bottom left
        if let Some(&bottom_left) = corners
            .iter()
            .find(|corner| connections[corner].contains(&grid[size - 2][0]))
        {
            grid[size - 1][0] = bottom_left;
            corners.remove(&bottom_left);
        } else {
            bail!("Cannot find bottom left corner");
        }

        // Right col
        for row in 1..size - 1 {
            if let Some(&edge) = edges
                .iter()
                .find(|edge| connections[edge].contains(&grid[row - 1][size - 1]))
            {
                grid[row][size - 1] = edge;
                edges.remove(&edge);
            } else {
                bail!("Cannot find connecting edge");
            }
        }

        // Bottom right
        if let Some(&bottom_right) = corners
            .iter()
            .find(|corner| connections[corner].contains(&grid[size - 2][size - 1]))
        {
            grid[size - 1][size - 1] = bottom_right;
            corners.remove(&bottom_right);
        } else {
            bail!("Cannot find bottom right corner");
        }

        // Bottom row
        for col in 1..size - 1 {
            if let Some(&edge) = edges
                .iter()
                .find(|edge| connections[edge].contains(&grid[size - 1][col - 1]))
            {
                grid[size - 1][col] = edge;
                edges.remove(&edge);
            } else {
                bail!("Cannot find connecting edge");
            }
        }

        // Inner
        for row in 1..size - 1 {
            for col in 1..size - 1 {
                if let Some(&inner) = inners.iter().find(|inner| {
                    let inner_connections = &connections[inner];

                    inner_connections.contains(&grid[row - 1][col])
                        && inner_connections.contains(&grid[row][col - 1])
                }) {
                    grid[row][col] = inner;
                    inners.remove(&inner);
                } else {
                    bail!("Cannot find inner");
                }
            }
        }

        Ok(grid)
    }

    /// Finds the actual coordinates (x, y) of `id` in the grid when the latter is in the correct
    /// orientation.
    fn find_coords(
        input: &str,
        ref_coords_1: Point2<i64>,
        ref_coords_2: Point2<i64>,
        ref_coords_3: Point2<i64>,
        id: u32,
    ) -> Result<String> {
        let connections = parse_input_into_connections(input)?;

        let grid = construct_grid(&connections)?;

        let coords_1 = find_location_in_grid(&grid, 1)?;
        let coords_2 = find_location_in_grid(&grid, 2)?;
        let coords_3 = find_location_in_grid(&grid, 3)?;
        let coords_id = find_location_in_grid(&grid, id)?;

        let ref_displacement_1_2 = ref_coords_2 - ref_coords_1;
        let ref_displacement_1_3 = ref_coords_3 - ref_coords_1;

        let displacement_1_2 = coords_2 - coords_1;
        let displacement_1_3 = coords_3 - coords_1;

        let Some(transform) = D4_TRANSFORMS.into_iter().find(|transform| {
            transform * displacement_1_2 == ref_displacement_1_2
                && transform * displacement_1_3 == ref_displacement_1_3
        }) else {
            bail!("Cannot find fitting transform");
        };

        let translate = ref_coords_1 - (transform * coords_1);
        let actual_coords_id = (transform * coords_id) + translate;

        Ok(format!("{},{}", actual_coords_id.x, actual_coords_id.y))
    }

    /// Finds the location of `id` inside the `grid`.
    ///
    /// Returns the (x, y) coordinates (as [Point2]) relative to origin at (row, col) = (0, 0).
    fn find_location_in_grid(grid: &[Vec<u32>], id: u32) -> Result<Point2<i64>> {
        let Some((row, col)) = grid.iter().enumerate().find_map(|(row, ids)| {
            ids.iter()
                .enumerate()
                .find_map(|(col, d)| (*d == id).then_some((row, col)))
        }) else {
            bail!("Cannot find ID: {}", id);
        };

        Ok(point![col.try_into()?, row.try_into()?])
    }

    const D4_TRANSFORMS: [Matrix2<i64>; 8] = [
        // e
        matrix![ 1,  0;
                 0,  1],
        // r
        matrix![ 0, -1;
                 1,  0],
        // r^2
        matrix![-1,  0;
                 0, -1],
        // r^3
        matrix![ 0,  1;
                -1,  0],
        // v
        matrix![-1,  0;
                 0,  1],
        // rv
        matrix![ 0, -1;
                -1,  0],
        // r^2v
        matrix![ 1,  0;
                 0, -1],
        // r^3v
        matrix![ 0,  1;
                 1,  0],
    ];

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 6);
        }

        #[test]
        fn example_2() {
            assert_eq!(
                find_coords(INPUT, point![11, 20], point![10, 22], point![12, 20], 7).unwrap(),
                "12,22"
            );
        }
    }
}
