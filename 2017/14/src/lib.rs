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

    use anyhow::Result;
    use itertools::Itertools;
    use pathfinding::prelude::strongly_connected_components;

    use aoc_2017_knot_hash::knot_hash;

    pub(super) fn part_1(input: &str) -> Result<u32> {
        (0..128)
            .map(|row| {
                let knot_hash = knot_hash(&format!("{}-{}", input, row))?;

                Ok(u128::from_str_radix(&knot_hash, 16)?.count_ones())
            })
            .sum()
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let ones = map_ones(input)?;
        let nodes = ones.iter().copied().collect::<Vec<_>>();

        Ok(strongly_connected_components(&nodes, |node| successors(node, &ones)).len())
    }

    /// (row, col)
    type Pos = (usize, usize);

    /// Maps the grid represented by Knot Hashes of the given key into a sparse set of [Pos]s of 1s.
    fn map_ones(key: &str) -> Result<HashSet<Pos>> {
        (0..128usize)
            .map(|row| {
                let knot_hash = knot_hash(&format!("{}-{}", key, row))?;

                let bits = u128::from_str_radix(&knot_hash, 16)?;

                Ok((0..128usize).filter_map(move |col| {
                    let mask = 1 << col;
                    if bits & mask == mask {
                        Some((row, col))
                    } else {
                        None
                    }
                }))
            })
            .flatten_ok()
            .collect()
    }

    fn successors(node: &Pos, ones: &HashSet<Pos>) -> Vec<Pos> {
        let &(row, col) = node;

        let mut successors = Vec::new();
        if row > 0 && ones.contains(&(row - 1, col)) {
            successors.push((row - 1, col));
        }
        if col < 127 && ones.contains(&(row, col + 1)) {
            successors.push((row, col + 1));
        }
        if row < 127 && ones.contains(&(row + 1, col)) {
            successors.push((row + 1, col));
        }
        if col > 0 && ones.contains(&(row, col - 1)) {
            successors.push((row, col - 1));
        }

        successors
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("flqrgnkx").unwrap(), 8108);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2("flqrgnkx").unwrap(), 1242);
        }
    }
}
