use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Context, Result, bail};
    use pathfinding::prelude::bfs;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        shortest_path(input, 71, 1024)
    }

    pub(super) fn part_2(input: &str) -> Result<String> {
        first_blocking_corrupted_byte(input, 71, 1024)
    }

    /// (x, y)
    type Byte = (u32, u32);

    fn parse_input_into_corrupted_bytes(input: &str) -> Result<Vec<Byte>> {
        input
            .lines()
            .map(|line| {
                let Some((x, y)) = line.split_once(',') else {
                    bail!("Cannot split input into x and y: {}", line);
                };

                let x = x.parse()?;
                let y = y.parse()?;

                Ok((x, y))
            })
            .collect()
    }

    fn shortest_path(input: &str, memory_size: u32, corrupted_bytes_count: usize) -> Result<usize> {
        let corrupted_bytes = parse_input_into_corrupted_bytes(input)?;
        if corrupted_bytes.is_empty() {
            bail!("Input is empty");
        }

        if memory_size < 1
            || corrupted_bytes
                .iter()
                .any(|(x, y)| *x >= memory_size || *y >= memory_size)
        {
            bail!("Invalid memory size for input");
        }

        if corrupted_bytes_count > corrupted_bytes.len() {
            bail!("Invalid corrupted bytes count for input");
        }

        let start = (0, 0);
        let end = (memory_size - 1, memory_size - 1);

        bfs(
            &start,
            |node| successors(node, memory_size, &corrupted_bytes[..corrupted_bytes_count]),
            |node| *node == end,
        )
        .and_then(|v| v.len().checked_sub(1)) // path include start
        .context("Cannot find shortest path")
    }

    fn successors(node: &Byte, memory_size: u32, corrupted_bytes: &[Byte]) -> Vec<Byte> {
        let (x, y) = *node;

        let mut successors = Vec::new();

        if y > 0 && !corrupted_bytes.contains(&(x, y - 1)) {
            successors.push((x, y - 1));
        }
        if x + 1 < memory_size && !corrupted_bytes.contains(&(x + 1, y)) {
            successors.push((x + 1, y));
        }
        if y + 1 < memory_size && !corrupted_bytes.contains(&(x, y + 1)) {
            successors.push((x, y + 1));
        }
        if x > 0 && !corrupted_bytes.contains(&(x - 1, y)) {
            successors.push((x - 1, y));
        }

        successors
    }

    fn first_blocking_corrupted_byte(
        input: &str,
        memory_size: u32,
        known_non_blocking_corrupted_bytes_count: usize,
    ) -> Result<String> {
        let corrupted_bytes = parse_input_into_corrupted_bytes(input)?;
        if corrupted_bytes.is_empty() {
            bail!("Input is empty");
        }

        if memory_size < 2 // at least 1 non-blocking and 1 blocking
            || corrupted_bytes
                .iter()
                .any(|(x, y)| *x >= memory_size || *y >= memory_size)
        {
            bail!("Invalid memory size for input");
        }

        if known_non_blocking_corrupted_bytes_count >= corrupted_bytes.len() {
            bail!("Invalid known non-blocking corrupted bytes count for input");
        }

        // Confirm that the tail is actually blocking.
        if !path_is_blocked(memory_size, &corrupted_bytes) {
            bail!("Path found even with all corrupted bytes included");
        }

        // Finding from the head takes too long, do binary search instead.
        let index = binary_search_first_blocking_corrupted_byte(
            known_non_blocking_corrupted_bytes_count,
            corrupted_bytes.len() - 1,
            memory_size,
            &corrupted_bytes,
        );

        corrupted_bytes
            .get(index)
            .map(|(x, y)| format!("{},{}", x, y))
            .context("Cannot retrieve corrupted byte at index: {}")
    }

    /// Finds the index of the first [Byte] into `corrupted_bytes` that will cause the path to be
    /// blocked.
    ///
    /// Use `lower_index` and `upper_index` to narrow down the range of indices to search.
    ///
    /// It is assummed that the [Byte] at `lower_index` will pass the test (path is not blocked) and
    /// that the [Byte] at `upper_index` will fail (path is blocked).
    fn binary_search_first_blocking_corrupted_byte(
        lower_index: usize,
        upper_index: usize,
        memory_size: u32,
        corrupted_bytes: &[Byte],
    ) -> usize {
        assert!(lower_index <= upper_index);

        let mid_index = (lower_index + upper_index).div_ceil(2);

        if mid_index == upper_index {
            return upper_index;
        }

        if path_is_blocked(memory_size, &corrupted_bytes[..=mid_index]) {
            binary_search_first_blocking_corrupted_byte(
                lower_index,
                mid_index,
                memory_size,
                corrupted_bytes,
            )
        } else {
            binary_search_first_blocking_corrupted_byte(
                mid_index,
                upper_index,
                memory_size,
                corrupted_bytes,
            )
        }
    }

    /// Checks whether the path is blocked with the given list of corrupted [Byte]s.
    fn path_is_blocked(memory_size: u32, corrupted_bytes: &[Byte]) -> bool {
        assert!(memory_size > 0);

        bfs(
            &(0, 0),
            |node| successors(node, memory_size, corrupted_bytes),
            |node| *node == (memory_size - 1, memory_size - 1),
        )
        .is_none()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "5,4
4,2
4,5
3,0
2,1
6,3
2,4
1,5
0,6
3,3
2,6
5,1
1,2
5,5
2,5
6,5
1,4
0,4
6,4
1,1
6,1
1,0
0,5
1,6
2,0";

        #[test]
        fn example_1() {
            assert_eq!(shortest_path(INPUT, 7, 12).unwrap(), 22);
        }

        #[test]
        fn example_2() {
            assert_eq!(first_blocking_corrupted_byte(INPUT, 7, 12).unwrap(), "6,1");
        }
    }
}
