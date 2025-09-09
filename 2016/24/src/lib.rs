use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{cmp::min, collections::HashMap};

    use anyhow::{Result, anyhow};
    use itertools::Itertools;
    use pathfinding::prelude::bfs;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        // This puzzle looks like it has 2 steps:
        //  (i) Find the shortest paths between each pair of checkpoints;
        // (ii) Find the optimal path visiting each checkpoint at least once (so, Travelling
        //      Salesman Path Problem).

        let (checkpoints, distances) = shortest_distances(input)?;

        shortest_path(&checkpoints, &distances).ok_or(anyhow!("Cannot find shortest path"))
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        // Part 2 modifies part 1's Travelling Salesman Path Problem to Travelling Salesman Problem.

        let (checkpoints, distances) = shortest_distances(input)?;

        shortest_circuit(&checkpoints, &distances).ok_or(anyhow!("Cannot find shortest circuit"))
    }

    /// (row, col)
    type Pos = (usize, usize);

    #[derive(PartialEq)]
    enum Duct {
        Wall,
        OpenPassage,
        Checkpoint(Checkpoint),
    }

    impl TryFrom<char> for Duct {
        type Error = anyhow::Error;

        fn try_from(value: char) -> std::result::Result<Self, Self::Error> {
            match value {
                '#' => Ok(Self::Wall),
                '.' => Ok(Self::OpenPassage),
                id if id.is_ascii_digit() => {
                    if let Some(id) = id.to_digit(10)
                        && id < 8
                    {
                        Ok(Self::Checkpoint(1 << id))
                    } else {
                        Err(anyhow!("Cannot convert ID or ID too large: {}", id))
                    }
                }
                _ => Err(anyhow!("Invalid duct: {}", value)),
            }
        }
    }

    /// Bit representing a checkpoint.
    ///
    /// Checkpoint IDs must start from 0 (bit 2 ^ 0 = 1) and run up to 7 (bit 2 ^ 7) max.
    type Checkpoint = u8;

    type Checkpoints = Vec<Checkpoint>;

    /// (from, to) => distance
    type Distances = HashMap<(Checkpoint, Checkpoint), usize>;

    /// Bit field that represents [Checkpoint]s that have been visited.
    type VisitedCheckpoints = u8;

    /// (visited_checkpoints, end_checkpoint) => path_distance
    type ShortestPaths = HashMap<(VisitedCheckpoints, Checkpoint), usize>;

    /// Parses the [Checkpoint]s and checkpoint-to-checkpoint distances from the input.
    fn shortest_distances(input: &str) -> Result<(Checkpoints, Distances)> {
        let grid = parse_input_into_grid(input)?;
        let checkpoints = checkpoints(&grid);

        let distances = checkpoints
            .iter()
            .tuple_combinations()
            .map(|((checkpoint_1, pos_1), (checkpoint_2, pos_2))| {
                let Some(distance) = shortest_distance(*pos_1, *pos_2, &grid) else {
                    return Err(anyhow!(
                        "Cannot find shortest distance from {:?} to {:?}",
                        pos_1,
                        pos_2
                    ));
                };

                // Add in both directions.
                Ok([
                    ((*checkpoint_1, *checkpoint_2), distance),
                    ((*checkpoint_2, *checkpoint_1), distance),
                ])
            })
            .flatten_ok()
            .collect::<Result<Distances>>()?;

        // Drop the positions because they are no longer needed.
        let checkpoints = checkpoints.into_keys().collect::<Checkpoints>();

        Ok((checkpoints, distances))
    }

    fn parse_input_into_grid(input: &str) -> Result<Vec<Vec<Duct>>> {
        input
            .lines()
            .map(|line| line.chars().map(Duct::try_from).collect::<Result<Vec<_>>>())
            .collect()
    }

    /// Locates the positions of every [Checkpoint].
    fn checkpoints(grid: &[Vec<Duct>]) -> HashMap<Checkpoint, Pos> {
        grid.iter()
            .enumerate()
            .flat_map(|(row, ducts)| {
                ducts
                    .iter()
                    .enumerate()
                    .filter_map(move |(col, duct)| match duct {
                        Duct::Checkpoint(checkpoint) => Some((*checkpoint, (row, col))),
                        _ => None,
                    })
            })
            .collect()
    }

    /// Finds the shortest distance from start to end position in the grid.
    ///
    /// start and end must not be [Duct::Wall]. grid must contain a border consisting of all walls.
    fn shortest_distance(start: Pos, end: Pos, grid: &[Vec<Duct>]) -> Option<usize> {
        bfs(&start, |node| successors(node, grid), |node| *node == end).map(|path| path.len() - 1)
    }

    fn successors(node: &Pos, grid: &[Vec<Duct>]) -> Vec<Pos> {
        let &(row, col) = node;

        [
            (row - 1, col),
            (row, col + 1),
            (row + 1, col),
            (row, col - 1),
        ]
        .into_iter()
        .filter(|(row, col)| grid[*row][*col] != Duct::Wall)
        .collect()
    }

    /// Finds the shortest path running from Checkpoint 1 (ID: 0) and visiting every other
    /// Checkpoint at least once.
    fn shortest_path(checkpoints: &Checkpoints, distances: &Distances) -> Option<usize> {
        let mut shortest_paths = HashMap::from([((1, 1), 0)]);

        for _ in 2..=checkpoints.len() {
            shortest_paths = extend_paths(shortest_paths, checkpoints, distances);
        }

        shortest_paths.into_values().min()
    }

    /// Finds the shortest circuit that visits every [Checkpoint] at least once.
    fn shortest_circuit(checkpoints: &Checkpoints, distances: &Distances) -> Option<usize> {
        let mut shortest_circuits = HashMap::from([((1, 1), 0)]);

        for _ in 2..=checkpoints.len() {
            shortest_circuits = extend_paths(shortest_circuits, checkpoints, distances);
        }

        shortest_circuits
            .into_iter()
            .map(|((_, end_checkpoint), distance)| distance + distances[&(end_checkpoint, 1)])
            .min()
    }

    /// Extends a [ShortestPaths] by introducting one more [Checkpoint] to the path.
    fn extend_paths(
        prev_shortest_paths: ShortestPaths,
        checkpoints: &Checkpoints,
        distances: &Distances,
    ) -> ShortestPaths {
        let mut next_shortest_paths = HashMap::new();

        for ((visited_checkpoints, end_checkpoint), path_distance) in prev_shortest_paths {
            for checkpoint in checkpoints {
                if visited_checkpoints & checkpoint == *checkpoint {
                    continue;
                }

                let visited_checkpoints = visited_checkpoints | checkpoint;

                let entry = next_shortest_paths
                    .entry((visited_checkpoints, *checkpoint))
                    .or_insert(usize::MAX);
                *entry = min(
                    *entry,
                    path_distance + distances[&(end_checkpoint, *checkpoint)],
                );
            }
        }

        next_shortest_paths
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"###########
#0.1.....2#
#.#######.#
#4.......3#
###########";

            assert_eq!(part_1(input).unwrap(), 14);
        }
    }
}
