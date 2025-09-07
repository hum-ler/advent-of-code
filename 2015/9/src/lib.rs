use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{
        cmp::{max, min},
        collections::HashMap,
    };

    use anyhow::{Context, Result, bail};
    use itertools::Itertools;

    pub(super) fn part_1(input: &str) -> Result<u32> {
        // See https://en.wikipedia.org/wiki/Held–Karp_algorithm.

        // This is a Travelling Saleman Path Problem.

        let nodes = parse_input_into_nodes(input)?;
        let distances = parse_input_into_distances(input, &nodes)?;

        // Drop the names, keep the bits.
        let nodes = nodes.values().copied().collect::<Vec<_>>();

        optimal_path(&nodes, &distances, Search::ShortestPath).context("Cannot find shortest path")
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let nodes = parse_input_into_nodes(input)?;
        let distances = parse_input_into_distances(input, &nodes)?;

        // Drop the names, keep the bits.
        let nodes = nodes.values().copied().collect::<Vec<_>>();

        optimal_path(&nodes, &distances, Search::LongestPath).context("Cannot find longest path")
    }

    /// A node, represented by a bit in [NodeBitField].
    type Node = u8;

    /// The bit field representing visited nodes.
    ///
    /// Note that u8 has 8 bits, meaning it can only represent up to 8 [Node]s!
    type NodeBitField = u8;

    /// name -> bit
    type Nodes<'a> = HashMap<&'a str, Node>;

    /// (node_from, node_to) -> distance
    type Distances = HashMap<(Node, Node), u32>;

    /// (last_node_in_sequence, visited_nodes) -> total_distance
    type OptimalPaths = HashMap<(Node, NodeBitField), u32>;

    /// Whether to search for the shortest path or longest path.
    #[derive(Clone, Copy)]
    enum Search {
        ShortestPath,
        LongestPath,
    }

    fn parse_input_into_nodes<'a>(input: &'a str) -> Result<Nodes<'a>> {
        let mut nodes = input
            .lines()
            .map(|line| {
                let Some((nodes, _)) = line.split_once(" = ") else {
                    bail!("Cannot extract nodes from input: {}", line);
                };

                let Some((node, other)) = nodes.split_once(" to ") else {
                    bail!("Cannot split input into node and other");
                };

                Ok([(node, Default::default()), (other, Default::default())])
            })
            .flatten_ok()
            .collect::<Result<HashMap<&str, u8>>>()?;

        // Calculate the bit representation.
        nodes.values_mut().enumerate().for_each(|(index, bit)| {
            *bit = 1 << index;
        });

        Ok(nodes)
    }

    fn parse_input_into_distances(input: &str, nodes: &Nodes) -> Result<Distances> {
        input
            .lines()
            .map(|line| {
                let Some((names, distance)) = line.split_once(" = ") else {
                    bail!("Cannot split input into names and distance: {}", input);
                };

                let Some((name, other)) = names.split_once(" to ") else {
                    bail!("Cannot split input into names: {}", names);
                };

                let distance = distance.parse::<u32>()?;

                Ok([
                    ((nodes[&name], nodes[&other]), distance),
                    ((nodes[&other], nodes[&name]), distance),
                ])
            })
            .flatten_ok()
            .collect()
    }

    /// Finds the total distance of the shortest or longest Hamiltonian path.
    fn optimal_path(nodes: &[Node], distances: &Distances, search: Search) -> Option<u32> {
        // Start with single-node paths.
        let mut optimal_paths = nodes
            .iter()
            .map(|node| ((*node, *node), 0))
            .collect::<OptimalPaths>();

        // Keep rebuilding the table from 2-node until all nodes are covered.
        for _ in 2..=nodes.len() {
            optimal_paths = extend_optimal_paths(optimal_paths, nodes, distances, search);
        }

        match search {
            Search::ShortestPath => optimal_paths.into_values().min(),
            Search::LongestPath => optimal_paths.into_values().max(),
        }
    }

    /// Extends the optimal paths by introducing one more node.
    fn extend_optimal_paths(
        prev_optimal_paths: OptimalPaths,
        nodes: &[Node],
        distances: &Distances,
        search: Search,
    ) -> OptimalPaths {
        let mut next_optimal_paths = HashMap::new();

        for ((last_node, node_bit_field), distance) in prev_optimal_paths {
            for node in nodes {
                if node_bit_field & node == *node {
                    continue;
                }

                let new_node_bit_field = node_bit_field | node;

                match search {
                    Search::ShortestPath => {
                        let entry = next_optimal_paths
                            .entry((*node, new_node_bit_field))
                            .or_insert(u32::MAX);
                        *entry = min(*entry, distance + distances[&(last_node, *node)]);
                    }
                    Search::LongestPath => {
                        let entry = next_optimal_paths
                            .entry((*node, new_node_bit_field))
                            .or_insert(0);
                        *entry = max(*entry, distance + distances[&(last_node, *node)]);
                    }
                }
            }
        }

        next_optimal_paths
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = "London to Dublin = 464
London to Belfast = 518
Dublin to Belfast = 141";

            assert_eq!(part_1(input).unwrap(), 605);
        }

        #[test]
        fn example_2() {
            let input = "London to Dublin = 464
London to Belfast = 518
Dublin to Belfast = 141";

            assert_eq!(part_2(input).unwrap(), 982);
        }
    }
}
