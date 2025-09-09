use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::cmp::max;

    use anyhow::{Result, anyhow};
    use pathfinding::prelude::bfs;

    pub(super) fn part_1(input: &str) -> Result<String> {
        bfs(
            &((0, 0), String::new()),
            |node| successors(node, input),
            |node| node.0 == (3, 3),
        )
        .and_then(|path| path.last().cloned())
        .map(|node| node.1)
        .ok_or(anyhow!("Cannot find shortest path"))
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        Ok(dfs_longest_path(((0, 0), String::new()), (3, 3), input))
    }

    /// (row, col)
    type Pos = (usize, usize);

    /// (pos, path)
    type Node = (Pos, String);

    /// Determines which doors in the 4 directions ('U', 'D', 'L', 'R') are open.
    fn doors_open(passcode: &str, path: &str) -> [bool; 4] {
        let digest = md5::compute(format!("{}{}", passcode, path));

        [
            digest[0] >> 4 > 0xa,
            digest[0] & 15 > 0xa,
            digest[1] >> 4 > 0xa,
            digest[1] & 15 > 0xa,
        ]
    }

    fn successors(node: &Node, passcode: &str) -> Vec<Node> {
        let ((row, col), path) = node;

        let [up, down, left, right] = doors_open(passcode, path);

        let mut successors = Vec::new();
        if up && *row > 0 {
            let mut extended_path = path.clone();
            extended_path.push('U');

            successors.push(((row - 1, *col), extended_path));
        }
        if down && *row < 3 {
            let mut extended_path = path.clone();
            extended_path.push('D');

            successors.push(((row + 1, *col), extended_path));
        }
        if left && *col > 0 {
            let mut extended_path = path.clone();
            extended_path.push('L');

            successors.push(((*row, col - 1), extended_path));
        }
        if right && *col < 3 {
            let mut extended_path = path.clone();
            extended_path.push('R');

            successors.push(((*row, col + 1), extended_path));
        }

        successors
    }

    /// Finds the longest path len using exhaustive DFS.
    fn dfs_longest_path(start_node: Node, end_pos: Pos, passcode: &str) -> usize {
        let mut longest_path = 0;

        let mut nodes = vec![start_node];
        while let Some(node) = nodes.pop() {
            if node.0 == end_pos {
                longest_path = max(longest_path, node.1.len());

                continue;
            }

            nodes.extend(successors(&node, passcode));
        }

        longest_path
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert!(part_1("hijkl").is_err());
            assert_eq!(part_1("ihgpwlah").unwrap(), "DDRRRD");
            assert_eq!(part_1("kglvqrro").unwrap(), "DDUDRLRRUDRD");
            assert_eq!(
                part_1("ulqzkmiv").unwrap(),
                "DRURDRUDDLLDLUURRDULRLDUUDDDRR"
            );
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2("ihgpwlah").unwrap(), 370);
            assert_eq!(part_2("kglvqrro").unwrap(), 492);
            assert_eq!(part_2("ulqzkmiv").unwrap(), 830);
        }
    }
}
