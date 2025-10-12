use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Result, anyhow};
    use pathfinding::prelude::dijkstra;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let (depth, target) = parse_input_into_depth_and_target(input)?;

        Ok(risk(Area::new(depth, target, 20)))
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let (depth, target) = parse_input_into_depth_and_target(input)?;

        rescue_time(Area::new(depth, target, 20))
    }

    type Pos = (usize, usize);

    fn parse_input_into_depth_and_target(input: &str) -> Result<(usize, Pos)> {
        let mut depth = None;
        let mut target = None;
        for line in input.lines() {
            if line.starts_with("depth: ") {
                let Some(token) = line.strip_prefix("depth: ") else {
                    return Err(anyhow!("Cannot extract depth from input: {}", line));
                };

                depth = Some(token.parse()?);
            } else if line.starts_with("target: ") {
                let Some((x, y)) = line
                    .strip_prefix("target: ")
                    .and_then(|s| s.split_once(','))
                else {
                    return Err(anyhow!("Cannot split input into x and y: {}", line));
                };

                target = Some((x.parse()?, y.parse()?));
            } else {
                return Err(anyhow!("Invalid input: {}", line));
            }
        }

        let Some(depth) = depth else {
            return Err(anyhow!("Invalid input (missing depth)"));
        };
        let Some(target) = target else {
            return Err(anyhow!("Invalid input (missing target)"));
        };

        Ok((depth, target))
    }

    #[derive(Clone, Copy)]
    enum Region {
        Rocky,
        Wet,
        Narrow,
    }

    impl From<usize> for Region {
        fn from(value: usize) -> Self {
            match value % 3 {
                0 => Region::Rocky,
                1 => Region::Wet,
                2 => Region::Narrow,
                _ => unreachable!(),
            }
        }
    }

    impl From<Region> for usize {
        fn from(value: Region) -> Self {
            value as Self
        }
    }

    struct Area {
        regions: Vec<Vec<Region>>,
        rows: usize,
        cols: usize,
        target: Pos,
    }

    impl Area {
        /// Creates a new [Area] from (0, 0) to the target + buffer size.
        fn new(depth: usize, target: Pos, buffer: usize) -> Self {
            let rows = target.1 + buffer + 1;
            let cols = target.0 + buffer + 1;

            let mut geologic_indices = vec![vec![0; cols]; rows];
            let mut erosion_levels = vec![vec![0; cols]; rows];
            for y in 0..rows {
                for x in 0..cols {
                    geologic_indices[y][x] = match (x, y) {
                        (0, 0) => 0,
                        (x, y) if x == target.0 && y == target.1 => 0,
                        (x, 0) => x * 16807,
                        (0, y) => y * 48271,
                        _ => erosion_levels[y][x - 1] * erosion_levels[y - 1][x],
                    };
                    erosion_levels[y][x] = (geologic_indices[y][x] + depth) % 20183;
                }
            }

            let regions = erosion_levels
                .into_iter()
                .map(|row| row.into_iter().map(Region::from).collect())
                .collect();

            Self {
                regions,
                rows,
                cols,
                target,
            }
        }
    }

    fn risk(area: Area) -> usize {
        area.regions
            .into_iter()
            .take(area.target.1 + 1)
            .flat_map(|row| row.into_iter().take(area.target.0 + 1).map(usize::from))
            .sum()
    }

    fn rescue_time(area: Area) -> Result<usize> {
        dijkstra(
            &((0, 0), Equipment::Torch),
            |node| successors(node, &area),
            |node| *node == (area.target, Equipment::Torch),
        )
        .map(|t| t.1)
        .ok_or(anyhow!("Cannot find shortest path"))
    }

    #[derive(Clone, Copy, Eq, Hash, PartialEq)]
    enum Equipment {
        Neither,
        ClimbingGear,
        Torch,
    }

    type Node = (Pos, Equipment);

    fn successors(node: &Node, area: &Area) -> Vec<(Node, usize)> {
        // Allow equipment change at the target.
        if *node == (area.target, Equipment::ClimbingGear) {
            return vec![((area.target, Equipment::Torch), 7)];
        }

        // Otherwise, always keep moving along.
        let ((x, y), prev_equipment) = *node;
        let mut successors = Vec::new();
        if y > 0 {
            let (next_equipment, cost) =
                equipment_and_cost(area.regions[y][x], area.regions[y - 1][x], prev_equipment);
            successors.push((((x, y - 1), next_equipment), cost));
        }

        if x < area.cols - 1 {
            let (next_equipment, cost) =
                equipment_and_cost(area.regions[y][x], area.regions[y][x + 1], prev_equipment);
            successors.push((((x + 1, y), next_equipment), cost));
        }

        if y < area.rows - 1 {
            let (next_equipment, cost) =
                equipment_and_cost(area.regions[y][x], area.regions[y + 1][x], prev_equipment);
            successors.push((((x, y + 1), next_equipment), cost));
        }

        if x > 0 {
            let (next_equipment, cost) =
                equipment_and_cost(area.regions[y][x], area.regions[y][x - 1], prev_equipment);
            successors.push((((x - 1, y), next_equipment), cost));
        }

        successors
    }

    /// Looks up the [Equipment] and cost (including equipment change) of transitioning from one
    /// [Region] to another.
    ///
    /// Avoids equipment change unless necessary. Charges 1 for the move, plus 7 if an equipment
    /// change is required.
    fn equipment_and_cost(from: Region, to: Region, equipment: Equipment) -> (Equipment, usize) {
        match (from, to, equipment) {
            (Region::Rocky, Region::Rocky, Equipment::ClimbingGear) => (Equipment::ClimbingGear, 1),
            (Region::Rocky, Region::Rocky, Equipment::Torch) => (Equipment::Torch, 1),
            (Region::Rocky, Region::Wet, Equipment::ClimbingGear) => (Equipment::ClimbingGear, 1),
            (Region::Rocky, Region::Wet, Equipment::Torch) => (Equipment::ClimbingGear, 8),
            (Region::Rocky, Region::Narrow, Equipment::ClimbingGear) => (Equipment::Torch, 8),
            (Region::Rocky, Region::Narrow, Equipment::Torch) => (Equipment::Torch, 1),
            (Region::Wet, Region::Rocky, Equipment::Neither) => (Equipment::ClimbingGear, 8),
            (Region::Wet, Region::Rocky, Equipment::ClimbingGear) => (Equipment::ClimbingGear, 1),
            (Region::Wet, Region::Wet, Equipment::Neither) => (Equipment::Neither, 1),
            (Region::Wet, Region::Wet, Equipment::ClimbingGear) => (Equipment::ClimbingGear, 1),
            (Region::Wet, Region::Narrow, Equipment::Neither) => (Equipment::Neither, 1),
            (Region::Wet, Region::Narrow, Equipment::ClimbingGear) => (Equipment::Neither, 8),
            (Region::Narrow, Region::Rocky, Equipment::Neither) => (Equipment::Torch, 8),
            (Region::Narrow, Region::Rocky, Equipment::Torch) => (Equipment::Torch, 1),
            (Region::Narrow, Region::Wet, Equipment::Neither) => (Equipment::Neither, 1),
            (Region::Narrow, Region::Wet, Equipment::Torch) => (Equipment::Neither, 8),
            (Region::Narrow, Region::Narrow, Equipment::Neither) => (Equipment::Neither, 1),
            (Region::Narrow, Region::Narrow, Equipment::Torch) => (Equipment::Torch, 1),
            _ => unreachable!("Invalid equipment for region"),
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(risk(Area::new(510, (10, 10), 5)), 114);
        }

        #[test]
        fn example_2() {
            assert_eq!(rescue_time(Area::new(510, (10, 10), 5)).unwrap(), 45);
        }
    }
}
