use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{collections::HashMap, str::FromStr};

    use anyhow::{Context, Result};
    use pathfinding::prelude::{bfs, dijkstra};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let tunnels = input.parse::<Tunnels>()?;

        let start = Node {
            pos: tunnels.start,
            keys: Vec::new(),
        };
        bfs(
            &start,
            |node| successors(node, &tunnels.grid),
            |node| node.keys.len() == tunnels.keys_count,
        )
        .map(|shortest_path| shortest_path.len() - 1)
        .context("Cannot find shortest path")
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let mut tunnels = input.parse::<Tunnels>()?;

        let mut edges = HashMap::new();
        for start in split(&mut tunnels) {
            find_edges(start, &tunnels.grid, &mut edges);
        }

        // The start positions are labelled by digits instead of '@'s after splitting.
        let start = SplitNode {
            pos_0: '0',
            pos_1: '1',
            pos_2: '2',
            pos_3: '3',
            keys: Vec::new(),
        };
        dijkstra(
            &start,
            |node| split_node_successors(node, &edges),
            |node| node.keys.len() == tunnels.keys_count,
        )
        .map(|t| t.1)
        .context("Cannot find shortest path")
    }

    /// (row, col)
    type Pos = (usize, usize);

    struct Tunnels {
        grid: Vec<Vec<char>>,
        start: Pos,
        keys_count: usize,
    }

    impl FromStr for Tunnels {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let grid = s
                .lines()
                .map(|line| line.chars().collect::<Vec<_>>())
                .collect::<Vec<_>>();

            let start = grid
                .iter()
                .enumerate()
                .find_map(|(row, chars)| {
                    chars
                        .iter()
                        .enumerate()
                        .find_map(|(col, ch)| (*ch == '@').then_some((row, col)))
                })
                .context("Cannot find start pos")?;

            let keys_count = grid
                .iter()
                .flatten()
                .filter(|&ch| ch.is_ascii_lowercase())
                .count();

            Ok(Self {
                grid,
                start,
                keys_count,
            })
        }
    }

    #[derive(Clone, Eq, Hash, PartialEq)]
    struct Node {
        pos: Pos,
        keys: Vec<char>,
    }

    fn successors(node: &Node, grid: &[Vec<char>]) -> Vec<Node> {
        [
            (node.pos.0 - 1, node.pos.1),
            (node.pos.0, node.pos.1 + 1),
            (node.pos.0 + 1, node.pos.1),
            (node.pos.0, node.pos.1 - 1),
        ]
        .into_iter()
        .filter_map(|pos| match grid[pos.0][pos.1] {
            '.' | '@' => Some(Node {
                pos,
                keys: node.keys.clone(),
            }),
            ch if ch.is_ascii_lowercase() => {
                let mut keys = node.keys.clone();
                if !keys.contains(&ch.to_ascii_uppercase()) {
                    keys.push(ch.to_ascii_uppercase());
                    keys.sort();
                }

                Some(Node { pos, keys })
            }
            ch if ch.is_ascii_uppercase() && node.keys.contains(&ch) => Some(Node {
                pos,
                keys: node.keys.clone(),
            }),
            _ => None,
        })
        .collect()
    }

    /// Splits the tunnels into 4 sections, by replacing '@' and its neighbouring [Pos]s with the
    /// well-known pattern.
    ///
    /// Returns the new start positions. These are marked in the map using digits in place of '@'s
    /// because we want to distinguish the 4 robots.
    fn split(tunnels: &mut Tunnels) -> [Pos; 4] {
        let (row, col) = tunnels.start;

        tunnels.grid[row][col] = '#';
        tunnels.grid[row - 1][col] = '#';
        tunnels.grid[row - 1][col + 1] = '0';
        tunnels.grid[row][col + 1] = '#';
        tunnels.grid[row + 1][col + 1] = '1';
        tunnels.grid[row + 1][col] = '#';
        tunnels.grid[row + 1][col - 1] = '2';
        tunnels.grid[row][col - 1] = '#';
        tunnels.grid[row - 1][col - 1] = '3';

        [
            (row - 1, col + 1),
            (row + 1, col + 1),
            (row + 1, col - 1),
            (row - 1, col - 1),
        ]
    }

    /// Condenses the map to a tree with nodes being the points of interest.
    ///
    /// Returns [from => [(to, cost)]].
    fn find_edges(start: Pos, grid: &[Vec<char>], edges: &mut HashMap<char, Vec<(char, u32)>>) {
        let mut nodes_to_explore = vec![start];
        let mut nodes_explored = Vec::new();
        while let Some(from) = nodes_to_explore.pop() {
            for (to, cost) in find_edges_from_node(from, grid) {
                if !nodes_explored.contains(&to) {
                    edges
                        .entry(grid[from.0][from.1])
                        .or_default()
                        .push((grid[to.0][to.1], cost));
                    edges
                        .entry(grid[to.0][to.1])
                        .or_default()
                        .push((grid[from.0][from.1], cost));

                    nodes_to_explore.push(to);
                }
            }
            nodes_explored.push(from);
        }
    }

    /// Finds the points of interest (start, keys, doors) that are reachable from the given node.
    ///
    /// Returns [(reachable_node, cost)].
    fn find_edges_from_node(node: Pos, grid: &[Vec<char>]) -> Vec<(Pos, u32)> {
        let mut edges = Vec::new();

        let mut snapshot = grid.to_vec();
        snapshot[node.0][node.1] = '#';
        let mut positions_to_explore = vec![
            ((node.0 - 1, node.1), 1),
            ((node.0, node.1 + 1), 1),
            ((node.0 + 1, node.1), 1),
            ((node.0, node.1 - 1), 1),
        ];
        while let Some((pos, cost)) = positions_to_explore.pop() {
            match snapshot[pos.0][pos.1] {
                '#' => {}
                ch if ch.is_ascii_alphanumeric() => {
                    edges.push((pos, cost));
                    snapshot[pos.0][pos.1] = '#';
                }
                '.' => {
                    snapshot[pos.0][pos.1] = '#';

                    positions_to_explore.extend([
                        ((pos.0 - 1, pos.1), cost + 1),
                        ((pos.0, pos.1 + 1), cost + 1),
                        ((pos.0 + 1, pos.1), cost + 1),
                        ((pos.0, pos.1 - 1), cost + 1),
                    ])
                }
                _ => unreachable!(),
            }
        }

        edges
    }

    #[derive(Clone, Eq, Hash, PartialEq)]
    struct SplitNode {
        pos_0: char,
        pos_1: char,
        pos_2: char,
        pos_3: char,
        keys: Vec<char>,
    }

    fn split_node_successors(
        node: &SplitNode,
        edges: &HashMap<char, Vec<(char, u32)>>,
    ) -> Vec<(SplitNode, u32)> {
        macro_rules! split_node_successors {
            ($node:expr, $edges:expr) => {
                split_node_successors!(@impl $node, $edges, pos_0, pos_1, pos_2, pos_3)
            };

            (@impl $node:expr, $edges:expr, $($field:ident),+) => {
                {
                    let mut successors = Vec::new();

                    $(
                        if let Some(node_edges) = $edges.get(&$node.$field) {
                            for (edge, cost) in node_edges {
                                if edge.is_ascii_lowercase() {
                                    let mut node = $node.clone();
                                    node.$field = *edge;

                                    if !node.keys.contains(edge) {
                                        node.keys.push(*edge);
                                        node.keys.sort();
                                    }

                                    successors.push((node, *cost));
                                } else if edge.is_ascii_digit()
                                    || (edge.is_ascii_uppercase() && $node.keys.contains(&edge.to_ascii_lowercase()))
                                {
                                    let mut node = $node.clone();
                                    node.$field = *edge;

                                    successors.push((node, *cost));
                                }
                            }
                        }
                    )+

                    successors
                }
            };
        }

        split_node_successors!(node, edges)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1_a() {
            let input = r"#########
#b.A.@.a#
#########";

            assert_eq!(part_1(input).unwrap(), 8);
        }

        #[test]
        fn example_1_b() {
            let input = r"########################
#f.D.E.e.C.b.A.@.a.B.c.#
######################.#
#d.....................#
########################";

            assert_eq!(part_1(input).unwrap(), 86);
        }

        #[test]
        fn example_1_c() {
            let input = r"########################
#...............b.C.D.f#
#.######################
#.....@.a.B.c.d.A.e.F.g#
########################";

            assert_eq!(part_1(input).unwrap(), 132);
        }

        #[test]
        fn example_1_d() {
            let input = r"#################
#i.G..c...e..H.p#
########.########
#j.A..b...f..D.o#
########@########
#k.E..a...g..B.n#
########.########
#l.F..d...h..C.m#
#################";

            assert_eq!(part_1(input).unwrap(), 136);
        }

        #[test]
        fn example_1_e() {
            let input = r"########################
#@..............ac.GI.b#
###d#e#f################
###A#B#C################
###g#h#i################
########################";

            assert_eq!(part_1(input).unwrap(), 81);
        }

        #[test]
        fn example_2_a() {
            let input = r"#######
#a.#Cd#
##...##
##.@.##
##...##
#cB#Ab#
#######";

            assert_eq!(part_2(input).unwrap(), 8);
        }

        #[test]
        fn example_2_b() {
            let input = r"###############
#d.ABC.#.....a#
######...######
######.@.######
######...######
#b.....#.....c#
###############";

            assert_eq!(part_2(input).unwrap(), 24);
        }

        #[test]
        fn example_2_c() {
            let input = r"#############
#DcBa.#.GhKl#
#.###...#I###
#e#d#.@.#j#k#
###C#...###J#
#fEbA.#.FgHi#
#############";

            assert_eq!(part_2(input).unwrap(), 32);
        }

        #[test]
        fn example_2_d() {
            let input = r"#############
#g#f.D#..h#l#
#F###e#E###.#
#dCba...BcIJ#
#####.@.#####
#nK.L...G...#
#M###N#H###.#
#o#m..#i#jk.#
#############";

            assert_eq!(part_2(input).unwrap(), 72);
        }
    }
}
