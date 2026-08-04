use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::HashMap;

    use anyhow::{Context, Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let map = input.parse::<Map>()?;

        let connections = map.to_directed_connections();

        longest_path(
            (0, 1),
            (map.size - 1, map.size - 2),
            0,
            Vec::new(),
            &connections,
        )
        .context("Cannot get longest path")
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let map = input.parse::<Map>()?;

        let connections = map.to_undirected_connections();

        longest_path(
            (0, 1),
            (map.size - 1, map.size - 2),
            0,
            Vec::new(),
            &connections,
        )
        .context("Cannot get longest path")
    }

    #[derive(Clone, Copy)]
    enum Tile {
        Path,
        Forest,
        UpOnly,
        RightOnly,
        DownOnly,
        LeftOnly,
    }

    impl TryFrom<char> for Tile {
        type Error = anyhow::Error;

        fn try_from(value: char) -> std::result::Result<Self, Self::Error> {
            match value {
                '.' => Ok(Self::Path),
                '#' => Ok(Self::Forest),
                '^' => Ok(Self::UpOnly),
                '>' => Ok(Self::RightOnly),
                'v' => Ok(Self::DownOnly),
                '<' => Ok(Self::LeftOnly),
                _ => Err(anyhow!("Invalid tile: {}", value)),
            }
        }
    }

    struct Map {
        tiles: Vec<Vec<Tile>>,
        size: usize,
    }

    impl std::str::FromStr for Map {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let tiles = s
                .lines()
                .map(|line| line.chars().map(char::try_into).collect::<Result<Vec<_>>>())
                .collect::<Result<Vec<_>>>()?;

            let size = tiles.len();
            if size < 3 {
                bail!("Input is empty or too small: {}", size);
            }

            if !tiles.iter().all(|row| row.len() == size) {
                bail!("Input is not square");
            }

            Ok(Self { tiles, size })
        }
    }

    impl Map {
        /// Creates a [Connections] that takes into account that some edges are unidirectional.
        fn to_directed_connections(&self) -> Connections {
            let mut connections = Connections::default();

            let mut nodes = self.find_nodes();

            while !nodes.is_empty() {
                if let Some(start) = nodes.pop() {
                    match self.trace_path_to_connected_node(start, &nodes) {
                        TraceResult::Undirected(end) => {
                            connections
                                .entry(start.pos)
                                .or_default()
                                .push((end.0.pos, end.1));
                            connections
                                .entry(end.0.pos)
                                .or_default()
                                .push((start.pos, end.1));

                            if let Some(index) = nodes.iter().position(|node| *node == end.0) {
                                nodes.swap_remove(index);
                            }
                        }
                        TraceResult::ForwardOnly(end) => {
                            connections
                                .entry(start.pos)
                                .or_default()
                                .push((end.0.pos, end.1));

                            if let Some(index) = nodes.iter().position(|node| *node == end.0) {
                                nodes.swap_remove(index);
                            }
                        }
                        TraceResult::ReverseOnly(end) => {
                            connections
                                .entry(end.0.pos)
                                .or_default()
                                .push((start.pos, end.1));

                            if let Some(index) = nodes.iter().position(|node| *node == end.0) {
                                nodes.swap_remove(index);
                            }
                        }
                    }
                }
            }

            connections
        }

        /// Creates a [Connections] that assumes all edges are bidirectional.
        fn to_undirected_connections(&self) -> Connections {
            let mut connections = Connections::default();

            let mut nodes = self.find_nodes();

            while !nodes.is_empty() {
                if let Some(start) = nodes.pop() {
                    match self.trace_path_to_connected_node(start, &nodes) {
                        TraceResult::Undirected(end)
                        | TraceResult::ForwardOnly(end)
                        | TraceResult::ReverseOnly(end) => {
                            connections
                                .entry(start.pos)
                                .or_default()
                                .push((end.0.pos, end.1));
                            connections
                                .entry(end.0.pos)
                                .or_default()
                                .push((start.pos, end.1));

                            if let Some(index) = nodes.iter().position(|node| *node == end.0) {
                                nodes.swap_remove(index);
                            }
                        }
                    }
                }
            }

            connections
        }

        /// Finds all the [Node]s in the [Map] ([Pos]s that can be entered from more than 2
        /// [Direction]s).
        fn find_nodes(&self) -> Vec<Node> {
            [
                Node {
                    pos: (0, 1),
                    from: Direction::Bottom,
                },
                Node {
                    pos: (self.size - 1, self.size - 2),
                    from: Direction::Top,
                },
            ]
            .into_iter()
            .chain(
                self.tiles
                    .iter()
                    .enumerate()
                    .skip(1)
                    .take(self.size - 2)
                    .flat_map(|(row, tiles)| {
                        tiles
                            .iter()
                            .enumerate()
                            .skip(1)
                            .take(self.size - 2)
                            .flat_map(move |(col, tile)| {
                                if matches!(tile, Tile::Forest) {
                                    return Vec::new();
                                }

                                let nodes = [
                                    ((row - 1, col), Direction::Top),
                                    ((row, col + 1), Direction::Right),
                                    ((row + 1, col), Direction::Bottom),
                                    ((row, col - 1), Direction::Left),
                                ]
                                .into_iter()
                                .filter_map(|((neighbour_row, neighbour_col), direction)| {
                                    (!matches!(
                                        self.tiles[neighbour_row][neighbour_col],
                                        Tile::Forest
                                    ))
                                    .then_some(Node {
                                        pos: (row, col),
                                        from: direction,
                                    })
                                })
                                .collect::<Vec<_>>();

                                if nodes.len() > 2 { nodes } else { Vec::new() }
                            })
                    }),
            )
            .collect()
        }

        /// Counts the number of steps from `from_node` to the any [Node] in `unnconnected_nodes`.
        ///
        /// Returns one of:
        /// - [TraceResult::Undirected] -- bidirectional edge;
        /// - [TraceResult::ForwardOnly] -- unidirectional edge (departing from `from_node`);
        /// - [TraceResult::ReverseOnly] -- unidirectional edge (arriving at `from_node`).
        fn trace_path_to_connected_node(
            &self,
            from_node: Node,
            unconnected_nodes: &[Node],
        ) -> TraceResult {
            let mut node = from_node.reverse_direction();
            let mut steps = 1; // reverse_direction moves 1 position
            let mut forward_only: Option<bool> = None;

            while !unconnected_nodes.contains(&node) {
                let Node {
                    pos: (row, col),
                    from: direction,
                } = node;

                node = match direction {
                    Direction::Bottom => match (
                        self.tiles[row][col - 1],
                        self.tiles[row - 1][col],
                        self.tiles[row][col + 1],
                    ) {
                        (Tile::Path, Tile::Forest, Tile::Forest) => Node {
                            pos: (row, col - 1),
                            from: Direction::Right,
                        },
                        (Tile::LeftOnly, Tile::Forest, Tile::Forest) => {
                            forward_only = forward_only.or(Some(true));

                            Node {
                                pos: (row, col - 1),
                                from: Direction::Right,
                            }
                        }
                        (Tile::RightOnly, Tile::Forest, Tile::Forest) => {
                            forward_only = forward_only.or(Some(false));

                            Node {
                                pos: (row, col - 1),
                                from: Direction::Right,
                            }
                        }
                        (Tile::Forest, Tile::Path, Tile::Forest) => Node {
                            pos: (row - 1, col),
                            from: Direction::Bottom,
                        },
                        (Tile::Forest, Tile::UpOnly, Tile::Forest) => {
                            forward_only = forward_only.or(Some(true));

                            Node {
                                pos: (row - 1, col),
                                from: Direction::Bottom,
                            }
                        }
                        (Tile::Forest, Tile::DownOnly, Tile::Forest) => {
                            forward_only = forward_only.or(Some(false));

                            Node {
                                pos: (row - 1, col),
                                from: Direction::Bottom,
                            }
                        }
                        (Tile::Forest, Tile::Forest, Tile::Path) => Node {
                            pos: (row, col + 1),
                            from: Direction::Left,
                        },
                        (Tile::Forest, Tile::Forest, Tile::RightOnly) => {
                            forward_only = forward_only.or(Some(true));

                            Node {
                                pos: (row, col + 1),
                                from: Direction::Left,
                            }
                        }
                        (Tile::Forest, Tile::Forest, Tile::LeftOnly) => {
                            forward_only = forward_only.or(Some(false));

                            Node {
                                pos: (row, col + 1),
                                from: Direction::Left,
                            }
                        }
                        _ => unreachable!(),
                    },
                    Direction::Left => match (
                        self.tiles[row - 1][col],
                        self.tiles[row][col + 1],
                        self.tiles[row + 1][col],
                    ) {
                        (Tile::Path, Tile::Forest, Tile::Forest) => Node {
                            pos: (row - 1, col),
                            from: Direction::Bottom,
                        },
                        (Tile::UpOnly, Tile::Forest, Tile::Forest) => {
                            forward_only = forward_only.or(Some(true));

                            Node {
                                pos: (row - 1, col),
                                from: Direction::Bottom,
                            }
                        }
                        (Tile::DownOnly, Tile::Forest, Tile::Forest) => {
                            forward_only = forward_only.or(Some(false));

                            Node {
                                pos: (row - 1, col),
                                from: Direction::Bottom,
                            }
                        }
                        (Tile::Forest, Tile::Path, Tile::Forest) => Node {
                            pos: (row, col + 1),
                            from: Direction::Left,
                        },
                        (Tile::Forest, Tile::RightOnly, Tile::Forest) => {
                            forward_only = forward_only.or(Some(true));

                            Node {
                                pos: (row, col + 1),
                                from: Direction::Left,
                            }
                        }
                        (Tile::Forest, Tile::LeftOnly, Tile::Forest) => {
                            forward_only = forward_only.or(Some(false));

                            Node {
                                pos: (row, col + 1),
                                from: Direction::Left,
                            }
                        }
                        (Tile::Forest, Tile::Forest, Tile::Path) => Node {
                            pos: (row + 1, col),
                            from: Direction::Top,
                        },
                        (Tile::Forest, Tile::Forest, Tile::DownOnly) => {
                            forward_only = forward_only.or(Some(true));

                            Node {
                                pos: (row + 1, col),
                                from: Direction::Top,
                            }
                        }
                        (Tile::Forest, Tile::Forest, Tile::UpOnly) => {
                            forward_only = forward_only.or(Some(false));

                            Node {
                                pos: (row + 1, col),
                                from: Direction::Top,
                            }
                        }
                        _ => unreachable!(),
                    },
                    Direction::Top => match (
                        self.tiles[row][col - 1],
                        self.tiles[row + 1][col],
                        self.tiles[row][col + 1],
                    ) {
                        (Tile::Path, Tile::Forest, Tile::Forest) => Node {
                            pos: (row, col - 1),
                            from: Direction::Right,
                        },
                        (Tile::LeftOnly, Tile::Forest, Tile::Forest) => {
                            forward_only = forward_only.or(Some(true));

                            Node {
                                pos: (row, col - 1),
                                from: Direction::Right,
                            }
                        }
                        (Tile::RightOnly, Tile::Forest, Tile::Forest) => {
                            forward_only = forward_only.or(Some(false));

                            Node {
                                pos: (row, col - 1),
                                from: Direction::Right,
                            }
                        }
                        (Tile::Forest, Tile::Path, Tile::Forest) => Node {
                            pos: (row + 1, col),
                            from: Direction::Top,
                        },
                        (Tile::Forest, Tile::DownOnly, Tile::Forest) => {
                            forward_only = forward_only.or(Some(true));

                            Node {
                                pos: (row + 1, col),
                                from: Direction::Top,
                            }
                        }
                        (Tile::Forest, Tile::UpOnly, Tile::Forest) => {
                            forward_only = forward_only.or(Some(false));

                            Node {
                                pos: (row + 1, col),
                                from: Direction::Top,
                            }
                        }
                        (Tile::Forest, Tile::Forest, Tile::Path) => Node {
                            pos: (row, col + 1),
                            from: Direction::Left,
                        },
                        (Tile::Forest, Tile::Forest, Tile::RightOnly) => {
                            forward_only = forward_only.or(Some(true));

                            Node {
                                pos: (row, col + 1),
                                from: Direction::Left,
                            }
                        }
                        (Tile::Forest, Tile::Forest, Tile::LeftOnly) => {
                            forward_only = forward_only.or(Some(false));

                            Node {
                                pos: (row, col + 1),
                                from: Direction::Left,
                            }
                        }
                        _ => unreachable!(),
                    },
                    Direction::Right => match (
                        self.tiles[row - 1][col],
                        self.tiles[row][col - 1],
                        self.tiles[row + 1][col],
                    ) {
                        (Tile::Path, Tile::Forest, Tile::Forest) => Node {
                            pos: (row - 1, col),
                            from: Direction::Bottom,
                        },
                        (Tile::UpOnly, Tile::Forest, Tile::Forest) => {
                            forward_only = forward_only.or(Some(true));

                            Node {
                                pos: (row - 1, col),
                                from: Direction::Bottom,
                            }
                        }
                        (Tile::DownOnly, Tile::Forest, Tile::Forest) => {
                            forward_only = forward_only.or(Some(false));

                            Node {
                                pos: (row - 1, col),
                                from: Direction::Bottom,
                            }
                        }
                        (Tile::Forest, Tile::Path, Tile::Forest) => Node {
                            pos: (row, col - 1),
                            from: Direction::Right,
                        },
                        (Tile::Forest, Tile::LeftOnly, Tile::Forest) => {
                            forward_only = forward_only.or(Some(true));

                            Node {
                                pos: (row, col - 1),
                                from: Direction::Right,
                            }
                        }
                        (Tile::Forest, Tile::RightOnly, Tile::Forest) => {
                            forward_only = forward_only.or(Some(false));

                            Node {
                                pos: (row, col - 1),
                                from: Direction::Right,
                            }
                        }
                        (Tile::Forest, Tile::Forest, Tile::Path) => Node {
                            pos: (row + 1, col),
                            from: Direction::Top,
                        },
                        (Tile::Forest, Tile::Forest, Tile::DownOnly) => {
                            forward_only = forward_only.or(Some(true));

                            Node {
                                pos: (row + 1, col),
                                from: Direction::Top,
                            }
                        }
                        (Tile::Forest, Tile::Forest, Tile::UpOnly) => {
                            forward_only = forward_only.or(Some(false));

                            Node {
                                pos: (row + 1, col),
                                from: Direction::Top,
                            }
                        }
                        _ => unreachable!(),
                    },
                };

                steps += 1;
            }

            match forward_only {
                Some(true) => TraceResult::ForwardOnly((node, steps)),
                Some(false) => TraceResult::ReverseOnly((node, steps)),
                None => TraceResult::Undirected((node, steps)),
            }
        }
    }

    /// (row, col)
    type Pos = (usize, usize);

    /// {src => [(dst, steps)]}
    type Connections = HashMap<Pos, Vec<(Pos, u32)>>;

    #[derive(Clone, Copy, Eq, Hash, PartialEq)]
    enum Direction {
        Top,
        Right,
        Bottom,
        Left,
    }

    #[derive(Clone, Copy, Eq, Hash, PartialEq)]
    struct Node {
        pos: Pos,
        from: Direction,
    }

    impl Node {
        /// Derives the [Node] just before this [Node], and enter that instead.
        ///
        /// Note that this should count as 1 step if tracing the path from [self].
        fn reverse_direction(&self) -> Self {
            let Node {
                pos: (row, col),
                from,
            } = *self;

            match from {
                Direction::Top => Self {
                    pos: (row - 1, col),
                    from: Direction::Bottom,
                },
                Direction::Right => Self {
                    pos: (row, col + 1),
                    from: Direction::Left,
                },
                Direction::Bottom => Self {
                    pos: (row + 1, col),
                    from: Direction::Top,
                },
                Direction::Left => Self {
                    pos: (row, col - 1),
                    from: Direction::Right,
                },
            }
        }
    }

    enum TraceResult {
        Undirected((Node, u32)),
        ForwardOnly((Node, u32)),
        ReverseOnly((Node, u32)),
    }

    fn longest_path(
        start: Pos,
        end: Pos,
        steps: u32,
        visited: Vec<Pos>,
        connections: &Connections,
    ) -> Option<u32> {
        if start == end {
            return Some(steps);
        }

        connections
            .get(&start)?
            .iter()
            .filter(|&(next_pos, _)| !visited.contains(next_pos))
            .filter_map(|(next_pos, steps_to_next_pos)| {
                let mut visited = visited.clone();
                visited.push(start);

                longest_path(
                    *next_pos,
                    end,
                    steps + steps_to_next_pos,
                    visited,
                    connections,
                )
            })
            .max()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "#.#####################
#.......#########...###
#######.#########.#.###
###.....#.>.>.###.#.###
###v#####.#v#.###.#.###
###.>...#.#.#.....#...#
###v###.#.#.#########.#
###...#.#.#.......#...#
#####.#.#.#######.#.###
#.....#.#.#.......#...#
#.#####.#.#.#########v#
#.#...#...#...###...>.#
#.#.#v#######v###.###v#
#...#.>.#...>.>.#.###.#
#####v#.#.###v#.#.###.#
#.....#...#...#.#.#...#
#.#########.###.#.#.###
#...###...#...#...#.###
###.###.#.###v#####v###
#...#...#.#.>.>.#.>.###
#.###.###.#.###.#.#v###
#.....###...###...#...#
#####################.#";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 94);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 154);
        }
    }
}
