use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{cmp::max, str::FromStr};

    use anyhow::{Context, Result, bail};
    use pathfinding::prelude::bfs;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        // There is no vertical blizzards in the first and last occupiable cols. So all blizzards
        // will wraparound when they hit the wall.

        let valley = input.parse::<Valley>()?;

        let goal = (valley.max_row + 1, valley.max_col);

        bfs(&((0, 1), valley), successors, |(pos, _)| *pos == goal)
            .and_then(|v| v.len().checked_sub(1))
            .context("Cannot get shortest path")
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let valley = input.parse::<Valley>()?;

        let goal = (valley.max_row + 1, valley.max_col);

        // Start to goal.
        let Some(leg_1) = bfs(&((0, 1), valley), successors, |(pos, _)| *pos == goal) else {
            bail!("Cannot find shortest path for leg 1");
        };
        let Some(leg_1_len) = leg_1.len().checked_sub(1) else {
            bail!("Cannot retrieve length of leg 1");
        };
        let Some(valley) = leg_1.last().map(|(_, valley)| valley.clone()) else {
            bail!("Cannot retrieve valley state after leg 1");
        };

        // Goal to start.
        let Some(leg_2) = bfs(&(goal, valley), successors, |(pos, _)| *pos == (0, 1)) else {
            bail!("Cannot find shortest path for leg 2");
        };
        let Some(leg_2_len) = leg_2.len().checked_sub(1) else {
            bail!("Cannot retrieve length of leg 2");
        };
        let Some(valley) = leg_2.last().map(|(_, valley)| valley.clone()) else {
            bail!("Cannot retrieve valley state after leg 2");
        };

        // Start to goal.
        let Some(leg_3_len) = bfs(&((0, 1), valley), successors, |(pos, _)| *pos == goal)
            .and_then(|v| v.len().checked_sub(1))
        else {
            bail!("Cannot find shortest path for leg 3");
        };

        Ok(leg_1_len + leg_2_len + leg_3_len)
    }

    /// (row, col)
    type Pos = (usize, usize);

    #[derive(Clone, Eq, Hash, PartialEq)]
    struct Valley {
        blizzards: [Vec<Pos>; 4],
        max_row: usize,
        max_col: usize,
    }

    impl Valley {
        fn move_blizzards(mut self) -> Self {
            self.blizzards[0]
                .iter_mut()
                .for_each(|(row, _)| *row = if *row > 1 { *row - 1 } else { self.max_row });
            self.blizzards[1]
                .iter_mut()
                .for_each(|(_, col)| *col = if *col < self.max_col { *col + 1 } else { 1 });
            self.blizzards[2]
                .iter_mut()
                .for_each(|(row, _)| *row = if *row < self.max_row { *row + 1 } else { 1 });
            self.blizzards[3]
                .iter_mut()
                .for_each(|(_, col)| *col = if *col > 1 { *col - 1 } else { self.max_col });

            self
        }

        fn is_open_space(&self, pos: Pos) -> bool {
            let (row, col) = pos;

            if row == 0 && col == 1 {
                return true;
            }

            if row == self.max_row + 1 && col == self.max_col {
                return true;
            }

            (1..=self.max_row).contains(&row)
                && (1..=self.max_col).contains(&col)
                && self.blizzards.iter().all(|v| !v.contains(&pos))
        }
    }

    impl FromStr for Valley {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let mut blizzards: [Vec<Pos>; 4] = Default::default();

            for (row, line) in s.lines().enumerate() {
                for (col, ch) in line.char_indices() {
                    match ch {
                        '#' | '.' => {}
                        '^' => blizzards[0].push((row, col)),
                        '>' => blizzards[1].push((row, col)),
                        'v' => blizzards[2].push((row, col)),
                        '<' => blizzards[3].push((row, col)),
                        _ => bail!("Invalid tile: {}", ch),
                    }
                }
            }

            let (max_row, max_col) = blizzards[3]
                .iter()
                .fold((usize::MIN, usize::MIN), |acc, pos| {
                    (max(acc.0, pos.0), max(acc.1, pos.1))
                });

            Ok(Self {
                blizzards,
                max_row,
                max_col,
            })
        }
    }

    fn successors(node: &(Pos, Valley)) -> Vec<(Pos, Valley)> {
        let (row, col) = node.0;
        let valley = node.1.clone().move_blizzards();

        let mut successors = Vec::new();

        if row > 0 && valley.is_open_space((row - 1, col)) {
            successors.push(((row - 1, col), valley.clone()));
        }
        if valley.is_open_space((row, col + 1)) {
            successors.push(((row, col + 1), valley.clone()));
        }
        if valley.is_open_space((row + 1, col)) {
            successors.push(((row + 1, col), valley.clone()));
        }
        if valley.is_open_space((row, col - 1)) {
            successors.push(((row, col - 1), valley.clone()));
        }
        if valley.is_open_space((row, col)) {
            successors.push(((row, col), valley.clone()));
        }

        successors
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"#.######
#>>.<^<#
#.<..<<#
#>v.><>#
#<^v^^>#
######.#";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 18);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 54);
        }
    }
}
