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

    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let grid = input.parse::<Grid>()?;

        find_circuit(&grid).map(|circuit| circuit.len().div_ceil(2))
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        // Sweeping left-to-right (or right-to-left), if we cross a vertical an odd number of times,
        // then we are inside the loop. For example (going left-to-right):
        //   i. O|IIII|O
        //  ii. OF----JI
        // iii. OL----7I
        // The following are not crossings:
        //   i. OF----7O
        //  ii. OL----JO
        //
        // To handle pipes that go all the way to the edge of the grid, we extend every row by 1
        // tile, and then scan from right to left instead.

        let grid = input.parse::<Grid>()?;

        let grid = prepare_grid(grid)?;

        Ok(count_inside_tiles(&grid))
    }

    enum Pipe {
        Vertical,
        Horizontal,
        ElbowL,
        ElbowJ,
        Elbow7,
        ElbowF,
        None,
        Start,
    }

    impl TryFrom<char> for Pipe {
        type Error = anyhow::Error;

        fn try_from(value: char) -> std::result::Result<Self, Self::Error> {
            match value {
                '|' => Ok(Self::Vertical),
                '-' => Ok(Self::Horizontal),
                'L' => Ok(Self::ElbowL),
                'J' => Ok(Self::ElbowJ),
                '7' => Ok(Self::Elbow7),
                'F' => Ok(Self::ElbowF),
                '.' => Ok(Self::None),
                'S' => Ok(Self::Start),
                _ => Err(anyhow!("Invalid pipe: {}", value)),
            }
        }
    }

    struct Grid {
        pipes: Vec<Vec<Pipe>>,
        rows: usize,
        cols: usize,
    }

    impl std::str::FromStr for Grid {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let pipes = s
                .lines()
                .map(|line| line.chars().map(char::try_into).collect::<Result<Vec<_>>>())
                .collect::<Result<Vec<_>>>()?;

            let rows = pipes.len();
            let cols = pipes.first().map_or(0, Vec::len);
            if rows == 0 || cols == 0 {
                bail!("Input is empty");
            }
            if !pipes.iter().all(|row| row.len() == cols) {
                bail!("Input is not a rectangle");
            }

            Ok(Self { pipes, rows, cols })
        }
    }

    /// (row, col)
    type Pos = (usize, usize);

    fn find_circuit(grid: &Grid) -> Result<HashSet<Pos>> {
        let Some(start) = grid.pipes.iter().enumerate().find_map(|(row, pipes)| {
            pipes
                .iter()
                .enumerate()
                .find_map(|(col, pipe)| matches!(pipe, Pipe::Start).then_some((row, col)))
        }) else {
            bail!("Cannot find start");
        };

        let mut circuit = HashSet::from([start]);

        let mut prev_pos = start;
        let Some((mut pos, _)) = find_connections(start, grid) else {
            bail!("Cannot find connections to start");
        };

        while pos != start {
            circuit.insert(pos);

            let Some((pos_1, pos_2)) = find_connections(pos, grid) else {
                bail!("Cannot find connections to pos: {:?}", pos);
            };

            (pos, prev_pos) = if pos_1 == prev_pos {
                (pos_2, pos)
            } else {
                (pos_1, pos)
            };
        }

        Ok(circuit)
    }

    fn find_connections(pos: Pos, grid: &Grid) -> Option<(Pos, Pos)> {
        let (row, col) = pos;
        let pipe = grid.pipes.get(row)?.get(col)?;

        let mut connections = Vec::new();

        if row > 0
            && let (
                Pipe::Elbow7 | Pipe::Vertical | Pipe::ElbowF | Pipe::Start,
                Pipe::ElbowJ | Pipe::Vertical | Pipe::ElbowL | Pipe::Start,
            ) = (grid.pipes.get(row - 1)?.get(col)?, pipe)
        {
            connections.push((row - 1, col))
        }

        if col + 1 < grid.cols
            && let (
                Pipe::ElbowJ | Pipe::Horizontal | Pipe::Elbow7 | Pipe::Start,
                Pipe::ElbowL | Pipe::Horizontal | Pipe::ElbowF | Pipe::Start,
            ) = (grid.pipes.get(row)?.get(col + 1)?, pipe)
        {
            connections.push((row, col + 1))
        }

        if row + 1 < grid.rows
            && let (
                Pipe::ElbowJ | Pipe::Vertical | Pipe::ElbowL | Pipe::Start,
                Pipe::Elbow7 | Pipe::Vertical | Pipe::ElbowF | Pipe::Start,
            ) = (grid.pipes.get(row + 1)?.get(col)?, pipe)
        {
            connections.push((row + 1, col))
        }

        if col > 0
            && let (
                Pipe::ElbowL | Pipe::Horizontal | Pipe::ElbowF | Pipe::Start,
                Pipe::ElbowJ | Pipe::Horizontal | Pipe::Elbow7 | Pipe::Start,
            ) = (grid.pipes.get(row)?.get(col - 1)?, pipe)
        {
            connections.push((row, col - 1))
        }

        (connections.len() == 2).then(|| (connections[0], connections[1]))
    }

    /// Prepares the given [Grid] for scanning by:
    ///   i. replacing all [Pipe]s that are not in the circuit with [Pipe::None];
    ///  ii. replacing [Pipe::Start] with the correct [Pipe] piece;
    /// iii. extending each row by a single [Pipe::None];
    ///  iv. updating [Grid::cols] (by incrementing by 1).
    fn prepare_grid(mut grid: Grid) -> Result<Grid> {
        let circuit = find_circuit(&grid)?;

        replace_start_pipe(&mut grid, &circuit)?;

        grid.pipes.iter_mut().enumerate().for_each(|(row, pipes)| {
            pipes.iter_mut().enumerate().for_each(|(col, pipe)| {
                if !circuit.contains(&(row, col)) {
                    *pipe = Pipe::None;
                }
            });
        });

        grid.pipes.iter_mut().for_each(|row| row.push(Pipe::None));
        grid.cols += 1;

        Ok(grid)
    }

    /// Replaces the [Pipe::Start] in `grid` with the actual [Pipe].
    ///
    /// Uses `circuit` to narrow down the [Pos] of [Pipe::Start] faster.
    fn replace_start_pipe(grid: &mut Grid, circuit: &HashSet<Pos>) -> Result<()> {
        let Some((row, col)) = circuit.iter().find_map(|&(row, col)| {
            matches!(grid.pipes.get(row)?.get(col)?, Pipe::Start).then(|| (row, col))
        }) else {
            bail!("Cannot find start");
        };

        let top_pipe = row
            .checked_sub(1)
            .and_then(|row| grid.pipes.get(row))
            .and_then(|row| row.get(col));
        let right_pipe = (col + 1 < grid.cols)
            .then_some(col + 1)
            .and_then(|col| grid.pipes.get(row).and_then(|row| row.get(col)));
        let bottom_pipe = (row + 1 < grid.rows)
            .then_some(row + 1)
            .and_then(|row| grid.pipes.get(row))
            .and_then(|row| row.get(col));
        let left_pipe = col
            .checked_sub(1)
            .and_then(|col| grid.pipes.get(row).and_then(|row| row.get(col)));

        let replacement = match (top_pipe, right_pipe, bottom_pipe, left_pipe) {
            (
                _,
                _,
                Some(Pipe::ElbowJ) | Some(Pipe::Vertical) | Some(Pipe::ElbowL),
                Some(Pipe::ElbowL) | Some(Pipe::Horizontal) | Some(Pipe::ElbowF),
            ) => Pipe::Elbow7,
            (
                _,
                Some(Pipe::ElbowJ) | Some(Pipe::Horizontal) | Some(Pipe::Elbow7),
                _,
                Some(Pipe::ElbowL) | Some(Pipe::Horizontal) | Some(Pipe::ElbowF),
            ) => Pipe::Horizontal,
            (
                _,
                Some(Pipe::ElbowJ) | Some(Pipe::Horizontal) | Some(Pipe::Elbow7),
                Some(Pipe::ElbowJ) | Some(Pipe::Vertical) | Some(Pipe::ElbowL),
                _,
            ) => Pipe::ElbowF,
            (
                Some(Pipe::Elbow7) | Some(Pipe::Vertical) | Some(Pipe::ElbowF),
                _,
                _,
                Some(Pipe::ElbowL) | Some(Pipe::Horizontal) | Some(Pipe::ElbowF),
            ) => Pipe::ElbowJ,
            (
                Some(Pipe::Elbow7) | Some(Pipe::Vertical) | Some(Pipe::ElbowF),
                _,
                Some(Pipe::ElbowJ) | Some(Pipe::Vertical) | Some(Pipe::ElbowL),
                _,
            ) => Pipe::Vertical,
            (
                Some(Pipe::Elbow7) | Some(Pipe::Vertical) | Some(Pipe::ElbowF),
                Some(Pipe::ElbowJ) | Some(Pipe::Horizontal) | Some(Pipe::Elbow7),
                _,
                _,
            ) => Pipe::ElbowL,
            _ => bail!("Invalid connection combination for start: {:?}", (row, col)),
        };

        if let Some(row) = grid.pipes.get_mut(row)
            && let Some(pipe) = row.get_mut(col)
        {
            *pipe = replacement;
        }

        Ok(())
    }

    /// Helper function that counts inside tiles.
    ///
    /// The input [Grid] is trusted without question. See the assumptions for [prepare_grid].
    fn count_inside_tiles(grid: &Grid) -> usize {
        let mut inside_tiles = 0;

        for row in 0..grid.rows {
            let mut is_inside = false;
            let mut prev_elbow = None;

            for col in (0..grid.cols).rev() {
                match grid.pipes[row][col] {
                    Pipe::Vertical => is_inside = !is_inside,
                    Pipe::Horizontal => {}
                    Pipe::ElbowL => match prev_elbow {
                        Some(Pipe::ElbowJ) => prev_elbow = None,
                        Some(Pipe::Elbow7) => {
                            prev_elbow = None;
                            is_inside = !is_inside;
                        }
                        _ => unreachable!(),
                    },
                    Pipe::ElbowJ => prev_elbow = Some(Pipe::ElbowJ),
                    Pipe::Elbow7 => prev_elbow = Some(Pipe::Elbow7),
                    Pipe::ElbowF => match prev_elbow {
                        Some(Pipe::Elbow7) => prev_elbow = None,
                        Some(Pipe::ElbowJ) => {
                            prev_elbow = None;
                            is_inside = !is_inside;
                        }
                        _ => unreachable!(),
                    },
                    Pipe::None => {
                        if is_inside {
                            inside_tiles += 1;
                        }
                    }
                    Pipe::Start => unreachable!(),
                }
            }
        }

        inside_tiles
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1_a() {
            let input = ".....
.S-7.
.|.|.
.L-J.
.....";

            assert_eq!(part_1(input).unwrap(), 4);

            let input = "-L|F7
7S-7|
L|7||
-L-J|
L|-JF";

            assert_eq!(part_1(input).unwrap(), 4);
        }

        #[test]
        fn example_1_b() {
            let input = "..F7.
.FJ|.
SJ.L7
|F--J
LJ...";

            assert_eq!(part_1(input).unwrap(), 8);
        }

        #[test]
        fn example_2_a() {
            let input = "...........
.S-------7.
.|F-----7|.
.||.....||.
.||.....||.
.|L-7.F-J|.
.|..|.|..|.
.L--J.L--J.
...........";

            assert_eq!(part_2(input).unwrap(), 4);
        }

        #[test]
        fn example_2_b() {
            let input = "..........
.S------7.
.|F----7|.
.||....||.
.||....||.
.|L-7F-J|.
.|..||..|.
.L--JL--J.
..........";

            assert_eq!(part_2(input).unwrap(), 4);
        }

        #[test]
        fn example_2_c() {
            let input = ".F----7F7F7F7F-7....
.|F--7||||||||FJ....
.||.FJ||||||||L7....
FJL7L7LJLJ||LJ.L-7..
L--J.L7...LJS7F-7L7.
....F-J..F7FJ|L7L7L7
....L7.F7||L7|.L7L7|
.....|FJLJ|FJ|F7|.LJ
....FJL-7.||.||||...
....L---J.LJ.LJLJ...";

            assert_eq!(part_2(input).unwrap(), 8);
        }

        #[test]
        fn example_2_d() {
            let input = "FF7FSF7F7F7F7F7F---7
L|LJ||||||||||||F--J
FL-7LJLJ||||||LJL-77
F--JF--7||LJLJ7F7FJ-
L---JF-JLJ.||-FJLJJ7
|F|F-JF---7F7-L7L|7|
|FFJF7L7F-JF7|JL---7
7-L-JL7||F7|L7F-7F7|
L.L7LFJ|||||FJL7||LJ
L7JLJL-JLJLJL--JLJ.L";

            assert_eq!(part_2(input).unwrap(), 10);
        }
    }
}
