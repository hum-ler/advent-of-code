use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{cmp::max, collections::HashSet, str::FromStr};

    use anyhow::{Result, anyhow};
    use itertools::Itertools;
    use pathfinding::prelude::bfs;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let nodes = input
            .lines()
            .skip_while(|&line| !line.starts_with("/dev/grid/node-x"))
            .map(str::parse::<Node>)
            .collect::<Result<Vec<_>>>()?;

        Ok(nodes
            .into_iter()
            .permutations(2)
            .filter(|permutation| {
                permutation[0].used > 0 && permutation[0].used <= permutation[1].avail
            })
            .count())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        // Some observations about the input:
        //   (i) there are a single 0T node, of size: 92T;
        //  (ii) nodes with used > 92T are all really huge and immoveable (used > 400T);
        // (iii) all other nodes have size: 85T - 94T, and used: 64T - 73T.
        // => nodes from (i) & (iii) are large enough to fit data from any other (i) & (iii) nodes,
        //    if its own data have been transferred somewhere else.

        let nodes = input
            .lines()
            .skip_while(|line| !line.starts_with("/dev/grid/node-x"))
            .map(str::parse::<Node>)
            .collect::<Result<Vec<_>>>()?;

        // Get the size of the grid.
        let (max_x, max_y) = nodes.iter().fold((usize::MIN, usize::MIN), |acc, node| {
            (max(acc.0, node.pos.0), max(acc.1, node.pos.1))
        });

        // Find the node with used: 0T, and use that to mark out all the immoveable nodes.
        let Some(zero_node) = nodes.iter().find(|node| node.used == 0) else {
            return Err(anyhow!("Cannot find zero node"));
        };
        let immoveables = nodes
            .iter()
            .filter_map(|node| (node.used > zero_node.size).then_some(node.pos))
            .collect::<HashSet<_>>();

        // The "node" in this context is (pos_of_zero_t, pos_of_goal_data).
        bfs(
            &(zero_node.pos, (max_x, 0)),
            |node| successors(node, max_x, max_y, &immoveables),
            |node| node.1 == (0, 0),
        )
        .map(|path| path.len() - 1) // path includes start
        .ok_or(anyhow!("Cannot find shortest path"))
    }

    /// (x, y)
    type Pos = (usize, usize);

    #[derive(Clone, Copy, Debug)]
    struct Node {
        pos: Pos,
        size: usize,
        used: usize,
        avail: usize,
    }

    impl FromStr for Node {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let tokens = s.split_whitespace().take(4).collect::<Vec<_>>();
            if tokens.len() != 4
                || !tokens[0].starts_with("/dev/grid/node-x")
                || !tokens[1].ends_with('T')
                || !tokens[2].ends_with('T')
                || !tokens[3].ends_with('T')
            {
                return Err(anyhow!("Cannot split input into tokens: {}", s));
            }

            let Some((x, y)) = tokens[0]
                .strip_prefix("/dev/grid/node-x")
                .and_then(|s| s.split_once("-y"))
            else {
                return Err(anyhow!("Cannot split input into x and y: {}", tokens[0]));
            };
            let Some(size) = tokens[1].strip_suffix('T') else {
                return Err(anyhow!("Cannot extract size from input: {}", tokens[1]));
            };
            let Some(used) = tokens[2].strip_suffix('T') else {
                return Err(anyhow!("Cannot extract used from input: {}", tokens[2]));
            };
            let Some(avail) = tokens[3].strip_suffix('T') else {
                return Err(anyhow!("Cannot extract avail from input: {}", tokens[3]));
            };

            let x = x.parse()?;
            let y = y.parse()?;
            let size = size.parse()?;
            let used = used.parse()?;
            let avail = avail.parse()?;

            if size != used + avail {
                return Err(anyhow!(
                    "used and avail does not add up to size: {} + {} != {}",
                    used,
                    avail,
                    size
                ));
            }

            Ok(Self {
                pos: (x, y),
                size,
                used,
                avail,
            })
        }
    }

    /// List all successor "nodes".
    ///
    /// The node in this context is (pos_of_zero_t, pos_of_goal_data). We "move" the 0T in the 4
    /// directions, taking care to check whether the target pos is immoveable, or if we are swapping
    /// places with the goal.
    fn successors(
        node: &(Pos, Pos),
        max_x: usize,
        max_y: usize,
        immovables: &HashSet<Pos>,
    ) -> Vec<(Pos, Pos)> {
        let &((x, y), goal) = node;

        let mut successors = Vec::new();
        if y > 0 && !immovables.contains(&(x, y - 1)) {
            if goal == (x, y - 1) {
                successors.push(((x, y - 1), (x, y)));
            } else {
                successors.push(((x, y - 1), goal));
            }
        }
        if x < max_x && !immovables.contains(&(x + 1, y)) {
            if goal == (x + 1, y) {
                successors.push(((x + 1, y), (x, y)));
            } else {
                successors.push(((x + 1, y), goal));
            }
        }
        if y < max_y && !immovables.contains(&(x, y + 1)) {
            if goal == (x, y + 1) {
                successors.push(((x, y + 1), (x, y)));
            } else {
                successors.push(((x, y + 1), goal));
            }
        }
        if x > 0 && !immovables.contains(&(x - 1, y)) {
            if goal == (x - 1, y) {
                successors.push(((x - 1, y), (x, y)));
            } else {
                successors.push(((x - 1, y), goal));
            }
        }

        successors
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_2() {
            let input = r"Filesystem            Size  Used  Avail  Use%
/dev/grid/node-x0-y0   10T    8T     2T   80%
/dev/grid/node-x0-y1   11T    6T     5T   54%
/dev/grid/node-x0-y2   32T   28T     4T   87%
/dev/grid/node-x1-y0    9T    7T     2T   77%
/dev/grid/node-x1-y1    8T    0T     8T    0%
/dev/grid/node-x1-y2   11T    7T     4T   63%
/dev/grid/node-x2-y0   10T    6T     4T   60%
/dev/grid/node-x2-y1    9T    8T     1T   88%
/dev/grid/node-x2-y2    9T    6T     3T   66%";

            assert_eq!(part_2(input).unwrap(), 7);
        }
    }
}
