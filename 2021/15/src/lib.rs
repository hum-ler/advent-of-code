use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Result, anyhow, bail};
    use pathfinding::prelude::dijkstra;

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let cavern = parse_input_into_cavern(input)?;
        if cavern.is_empty() {
            bail!("Invalid input (cavern is empty)");
        }

        dijkstra(
            &(0, 0),
            |node| successors(node, &cavern),
            |node| *node == (cavern.len() - 1, cavern.len() - 1),
        )
        .map(|t| t.1)
        .ok_or_else(|| anyhow!("Cannot find path with lowest risk"))
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let cavern = parse_input_into_cavern(input)?;
        if cavern.is_empty() {
            bail!("Invalid input (cavern is empty)");
        }

        dijkstra(
            &(0, 0),
            |node| successors_for_ext_pos(node, &cavern),
            |node| *node == (cavern.len() * 5 - 1, cavern.len() * 5 - 1),
        )
        .map(|t| t.1)
        .ok_or_else(|| anyhow!("Cannot find path with lowest risk"))
    }

    fn parse_input_into_cavern(input: &str) -> Result<Vec<Vec<u32>>> {
        input
            .lines()
            .map(|line| {
                line.chars()
                    .map(|ch| {
                        ch.to_digit(10)
                            .ok_or_else(|| anyhow!("Cannot convert input into digit: {}", ch))
                    })
                    .collect::<Result<Vec<_>>>()
            })
            .collect()
    }

    /// (row, col)
    type Pos = (usize, usize);

    fn successors(node: &Pos, cavern: &[Vec<u32>]) -> Vec<(Pos, u32)> {
        let mut successors = Vec::new();

        let size = cavern.len();

        let (row, col) = *node;
        if row >= size || col >= size {
            return successors;
        }

        if row > 0 {
            successors.push(((row - 1, col), cavern[row - 1][col]));
        }
        if col < size - 1 {
            successors.push(((row, col + 1), cavern[row][col + 1]));
        }
        if row < size - 1 {
            successors.push(((row + 1, col), cavern[row + 1][col]));
        }
        if col > 0 {
            successors.push(((row, col - 1), cavern[row][col - 1]));
        }

        successors
    }

    fn risk_for_ext_pos(ext_pos: Pos, cavern: &[Vec<u32>]) -> Option<u32> {
        let size = cavern.len();

        let (ext_row, ext_col) = ext_pos;
        if ext_row >= size * 5 || ext_col >= size * 5 {
            return None;
        }

        let (row, col) = (ext_row % size, ext_col % size);
        let (row_quotient, col_quotient) = (ext_row / size, ext_col / size);

        let risk = cavern[row][col] + row_quotient as u32 + col_quotient as u32;

        // min risk = (min base risk) 1 + (min row quotient) 0 + (min col quotient) 0 = 1
        // max risk = (max base risk) 9 + (max row quotient) 4 + (max col quotient) 4 = 17
        if risk > 9 { Some(risk - 9) } else { Some(risk) }
    }

    fn successors_for_ext_pos(node: &Pos, cavern: &[Vec<u32>]) -> Vec<(Pos, u32)> {
        let mut successors = Vec::new();

        let (row, col) = *node;
        let size = cavern.len();

        if row > 0
            && let Some(risk) = risk_for_ext_pos((row - 1, col), cavern)
        {
            successors.push(((row - 1, col), risk));
        }
        if col < size * 5 - 1
            && let Some(risk) = risk_for_ext_pos((row, col + 1), cavern)
        {
            successors.push(((row, col + 1), risk));
        }
        if row < size * 5 - 1
            && let Some(risk) = risk_for_ext_pos((row + 1, col), cavern)
        {
            successors.push(((row + 1, col), risk));
        }
        if col > 0
            && let Some(risk) = risk_for_ext_pos((row, col - 1), cavern)
        {
            successors.push(((row, col - 1), risk));
        }

        successors
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"1163751742
1381373672
2136511328
3694931569
7463417111
1319128137
1359912421
3125421639
1293138521
2311944581";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 40);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 315);
        }
    }
}
