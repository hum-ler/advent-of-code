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

    use anyhow::{Result, anyhow};
    use pathfinding::prelude::{bfs, bfs_reach};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let fav_number = input.parse::<usize>()?;

        shortest_path((1, 1), (31, 39), fav_number)
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let fav_number = input.parse::<usize>()?;

        reachable_up_to_50_steps((1, 1), fav_number)
    }

    fn shortest_path(start: Pos, end: Pos, fav_number: usize) -> Result<usize> {
        let mut cache = HashMap::new();
        cache.entry(start).or_insert(true);

        bfs(
            &start,
            |node| successors(node, fav_number, &mut cache),
            |node| *node == end,
        )
        .map(|path| path.len() - 1) // path includes start
        .ok_or(anyhow!("Cannot find fewest steps"))
    }

    fn reachable_up_to_50_steps(start: Pos, fav_number: usize) -> Result<usize> {
        let mut cache = HashMap::new();
        cache.entry(start).or_insert(true);

        Ok(bfs_reach((start, 0), |node| {
            reachables(node, 50, fav_number, &mut cache)
        })
        .count())
    }

    /// (x, y)
    type Pos = (usize, usize);

    fn is_open_space(pos: &Pos, fav_number: usize) -> bool {
        let &(x, y) = pos;

        (x * x + 3 * x + 2 * x * y + y + y * y + fav_number).count_ones() & 1 == 0
    }

    fn successors(node: &Pos, fav_number: usize, cache: &mut HashMap<Pos, bool>) -> Vec<Pos> {
        let &(x, y) = node;

        let mut successors = vec![(x + 1, y), (x, y + 1)];
        if x > 0 {
            successors.push((x - 1, y));
        }
        if y > 0 {
            successors.push((x, y - 1));
        }

        successors
            .into_iter()
            .filter(|pos| {
                if cache.contains_key(pos) {
                    cache[pos]
                } else {
                    *cache.entry(*pos).or_insert(is_open_space(pos, fav_number))
                }
            })
            .collect()
    }

    fn reachables(
        node: &(Pos, usize),
        cut_off: usize,
        fav_number: usize,
        cache: &mut HashMap<Pos, bool>,
    ) -> Vec<(Pos, usize)> {
        let &((x, y), steps) = node;

        if steps >= cut_off {
            return Vec::new();
        }

        let mut reachables = vec![(x + 1, y), (x, y + 1)];
        if x > 0 {
            reachables.push((x - 1, y));
        }
        if y > 0 {
            reachables.push((x, y - 1));
        }

        reachables
            .into_iter()
            .filter(|pos| {
                if cache.contains_key(pos) {
                    false
                } else {
                    *cache.entry(*pos).or_insert(is_open_space(pos, fav_number))
                }
            })
            .map(|pos| (pos, steps + 1))
            .collect()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(shortest_path((1, 1), (7, 4), 10).unwrap(), 11);
        }
    }
}
