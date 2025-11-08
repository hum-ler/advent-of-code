use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{
        collections::{HashMap, HashSet},
        str::FromStr,
    };

    use anyhow::{Context, Result, anyhow, bail};
    use itertools::Itertools;

    use aoc_2019_intcode::Intcode;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let camera_output = draw_camera_output(input)?;

        sum_alignment_parameters(camera_output.trim())
    }

    pub(super) fn part_2(input: &str) -> Result<isize> {
        // To make things easier, we are going to assume:
        //   (i) the robot starts at one end of the path, and traverses to the other end;
        //  (ii) the robot does not need to turn at intersections;
        // (iii) the robot does not need to backtrack;
        //  (iv) the entire movement sequence can be constructed solely using the 3 formulae;
        //   (v) a formula cannot contain another formula.
        //
        // The movement (and substrings) are too short to bother with
        // [suffix array](https://en.wikipedia.org/wiki/Suffix_array) or rolling hashes
        // (https://en.wikipedia.org/wiki/Rabin–Karp_algorithm).

        let camera_output = draw_camera_output(input)?;

        let movement = trace_path(camera_output.trim())?;

        let substrings = repeated_substrings(&movement)
            .into_iter()
            .filter(|&substring| sequence_to_string(substring).len() <= 20) // formula too long
            .collect::<Vec<_>>();

        let (indices, formulae) = substrings
            .into_iter()
            .combinations(3)
            .find_map(|combination| {
                composable_from_substrings(&movement, &combination)
                    .filter(|indices| indices.len() <= 10) // routine too long
                    .map(|indices| (indices, combination))
            })
            .context("Cannot find forumulae combination")?;
        if formulae.len() != 3 {
            bail!("Unexpected formulae count: {}", formulae.len());
        }

        let main_movement_routine = indices
            .into_iter()
            .map(|index| match index {
                0 => Ok("A"),
                1 => Ok("B"),
                2 => Ok("C"),
                d => Err(anyhow!("Invalid index: {}", d)),
            })
            .collect::<Result<Vec<_>>>()?
            .join(",");

        let routine = format!(
            "{}\n{}\n{}\n{}\nn\n",
            main_movement_routine,
            sequence_to_string(formulae[0]),
            sequence_to_string(formulae[1]),
            sequence_to_string(formulae[2])
        );

        dust_collected(input, &routine)
    }

    /// (row, col)
    type Pos = (usize, usize);

    fn draw_camera_output(program: &str) -> Result<String> {
        let mut intcode = program.parse::<Intcode>()?;

        intcode.run()?;

        intcode
            .output_array
            .into_iter()
            .map(|value| char::from_u32(value as u32))
            .collect::<Option<String>>()
            .context("Cannot collect output into string")
    }

    enum Direction {
        Up,
        Right,
        Down,
        Left,
    }

    struct CameraOutput {
        grid: Vec<Vec<char>>,
        rows: usize,
        cols: usize,
        pos: Pos,
        direction: Direction,
    }

    impl FromStr for CameraOutput {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let grid = s
                .lines()
                .map(|line| line.chars().filter(|ch| *ch != '\n').collect::<Vec<_>>())
                .collect::<Vec<_>>();
            let rows = grid.len();
            let cols = grid.first().map_or(0, Vec::len);

            let pos = grid
                .iter()
                .enumerate()
                .find_map(|(row, chars)| {
                    chars.iter().enumerate().find_map(|(col, ch)| {
                        matches!(ch, '^' | '>' | 'v' | '<').then_some((row, col))
                    })
                })
                .context("Cannot find robot pos")?;

            let direction = match grid[pos.0][pos.1] {
                '^' => Direction::Up,
                '>' => Direction::Right,
                'v' => Direction::Down,
                '<' => Direction::Left,
                ch => bail!("Invalid robot direction: {}", ch),
            };

            Ok(Self {
                grid,
                rows,
                cols,
                pos,
                direction,
            })
        }
    }

    impl CameraOutput {
        fn scaffold_in_front(&self) -> bool {
            let pos = match self.direction {
                Direction::Up => (self.pos.0 > 0).then(|| (self.pos.0 - 1, self.pos.1)),
                Direction::Right => {
                    (self.pos.1 < self.cols - 1).then(|| (self.pos.0, self.pos.1 + 1))
                }
                Direction::Down => {
                    (self.pos.0 < self.rows - 1).then(|| (self.pos.0 + 1, self.pos.1))
                }
                Direction::Left => (self.pos.1 > 0).then(|| (self.pos.0, self.pos.1 - 1)),
            };

            pos.is_some_and(|pos| self.grid[pos.0][pos.1] == '#')
        }

        fn scaffold_on_the_left(&self) -> bool {
            let pos = match self.direction {
                Direction::Up => (self.pos.1 > 0).then(|| (self.pos.0, self.pos.1 - 1)),
                Direction::Right => (self.pos.0 > 0).then(|| (self.pos.0 - 1, self.pos.1)),
                Direction::Down => {
                    (self.pos.1 < self.cols - 1).then(|| (self.pos.0, self.pos.1 + 1))
                }
                Direction::Left => {
                    (self.pos.0 < self.rows - 1).then(|| (self.pos.0 + 1, self.pos.1))
                }
            };

            pos.is_some_and(|pos| self.grid[pos.0][pos.1] == '#')
        }

        fn scaffold_on_the_right(&self) -> bool {
            let pos = match self.direction {
                Direction::Up => (self.pos.1 < self.cols - 1).then(|| (self.pos.0, self.pos.1 + 1)),
                Direction::Right => {
                    (self.pos.0 < self.rows - 1).then(|| (self.pos.0 + 1, self.pos.1))
                }
                Direction::Down => (self.pos.1 > 0).then(|| (self.pos.0, self.pos.1 - 1)),
                Direction::Left => (self.pos.0 > 0).then(|| (self.pos.0 - 1, self.pos.1)),
            };

            pos.is_some_and(|pos| self.grid[pos.0][pos.1] == '#')
        }

        fn step_forward(&mut self) -> Result<()> {
            self.pos = match self.direction {
                Direction::Up => {
                    if self.pos.0 == 0 {
                        return Err(anyhow!("pos row underflow"));
                    }

                    (self.pos.0 - 1, self.pos.1)
                }
                Direction::Right => {
                    if self.pos.1 == self.cols - 1 {
                        return Err(anyhow!("pos col overflow"));
                    }

                    (self.pos.0, self.pos.1 + 1)
                }
                Direction::Down => {
                    if self.pos.0 == self.rows - 1 {
                        return Err(anyhow!("pos row overflow"));
                    }

                    (self.pos.0 + 1, self.pos.1)
                }
                Direction::Left => {
                    if self.pos.1 == 0 {
                        return Err(anyhow!("pos col underflow"));
                    }

                    (self.pos.0, self.pos.1 - 1)
                }
            };

            Ok(())
        }

        fn turn_left(&mut self) {
            self.direction = match self.direction {
                Direction::Up => Direction::Left,
                Direction::Right => Direction::Up,
                Direction::Down => Direction::Right,
                Direction::Left => Direction::Down,
            }
        }

        fn turn_right(&mut self) {
            self.direction = match self.direction {
                Direction::Up => Direction::Right,
                Direction::Right => Direction::Down,
                Direction::Down => Direction::Left,
                Direction::Left => Direction::Up,
            }
        }
    }

    fn sum_alignment_parameters(camera_output: &str) -> Result<usize> {
        let camera_output = camera_output.parse::<CameraOutput>()?;

        Ok(camera_output
            .grid
            .iter()
            .enumerate()
            .skip(1)
            .take(camera_output.rows - 2)
            .flat_map(|(row, chars)| {
                chars
                    .iter()
                    .enumerate()
                    .skip(1)
                    .take(camera_output.cols - 2)
                    .filter_map(|(col, ch)| {
                        (*ch != '.' && is_intersection((row, col), &camera_output))
                            .then_some((row, col))
                    })
                    .collect::<Vec<_>>() // avoid moving camera_output
            })
            .map(|(row, col)| row * col)
            .sum())
    }

    fn is_intersection(pos: Pos, camera_output: &CameraOutput) -> bool {
        let (row, col) = pos;

        if !(1..camera_output.rows - 1).contains(&row)
            || !(1..camera_output.cols - 1).contains(&col)
        {
            return false;
        }

        [
            pos,
            (row - 1, col),
            (row, col + 1),
            (row + 1, col),
            (row, col - 1),
        ]
        .into_iter()
        .all(|(row, col)| camera_output.grid[row][col] != '.')
    }

    #[derive(Debug, Eq, Hash, PartialEq)]
    enum Movement {
        Left,
        Right,
        Forward(u32),
    }

    impl From<&Movement> for String {
        fn from(value: &Movement) -> Self {
            match value {
                Movement::Left => String::from('L'),
                Movement::Right => String::from('R'),
                Movement::Forward(d) => d.to_string(),
            }
        }
    }

    /// Converts a sequence of [Movement]s into an input string for the ASCII program.
    ///
    /// Uses ',' as separator.
    fn sequence_to_string<'a>(sequence: impl IntoIterator<Item = &'a Movement>) -> String {
        sequence
            .into_iter()
            .fold(String::new(), |mut acc, movement| {
                if !acc.is_empty() {
                    acc.push(',');
                }

                acc.push_str(&String::from(movement));

                acc
            })
    }

    /// Derives the [Movement] sequence for the vacuum robot from the given [CameraOutput].
    ///
    /// Assumes that:
    ///   (i) the robot starts at one end of the path, and traverses to the other end;
    ///  (ii) the robot does not need to turn at intersections;
    /// (iii) the robot does not need to backtrack.
    fn trace_path(camera_output: &str) -> Result<Vec<Movement>> {
        let mut camera_output = camera_output.parse::<CameraOutput>()?;

        let mut path = Vec::new();
        loop {
            if camera_output.scaffold_in_front() {
                camera_output.step_forward()?;
                if matches!(path.last(), Some(&Movement::Forward(_))) {
                    let Some(Movement::Forward(x)) = path.pop() else {
                        bail!("Cannot pop path");
                    };

                    path.push(Movement::Forward(x + 1));
                } else {
                    path.push(Movement::Forward(1));
                }
            } else if camera_output.scaffold_on_the_left() {
                camera_output.turn_left();
                path.push(Movement::Left);
            } else if camera_output.scaffold_on_the_right() {
                camera_output.turn_right();
                path.push(Movement::Right);
            } else {
                break;
            }
        }

        Ok(path)
    }

    /// Finds all the substrings that is repeated at least once in the string itself.
    fn repeated_substrings(string: &[Movement]) -> HashSet<&[Movement]> {
        let mut repeated_substrings = HashSet::new();

        let mut len = string.len();
        loop {
            len -= 1;
            if len < 2 {
                break;
            }

            let mut hashes = HashMap::new();
            string.windows(len).enumerate().for_each(|(index, window)| {
                if !hashes.contains_key(&window) {
                    hashes.entry(window).or_insert(index);

                // Repeated pattern should not overlap.
                } else if index >= hashes[&window] + len {
                    repeated_substrings.insert(window);
                }
            });
        }

        repeated_substrings
    }

    /// Checks whether the given string can be composed entirely out of the given substrings.
    ///
    /// Assumes that:
    ///  (i) substrings can used more than once.
    /// (ii) substrings can be left unused.
    ///
    /// Returns the sequence of indices of substrings that will recreate the string, or None if such
    /// a sequence cannot be found.
    fn composable_from_substrings(
        string: &[Movement],
        substrings: &[&[Movement]],
    ) -> Option<Vec<usize>> {
        composable_from_substrings_helper(Vec::new(), string, substrings)
    }

    fn composable_from_substrings_helper(
        indices: Vec<usize>,
        string: &[Movement],
        substrings: &[&[Movement]],
    ) -> Option<Vec<usize>> {
        if string.is_empty() {
            return Some(indices);
        }

        substrings
            .iter()
            .enumerate()
            .find_map(|(index, substring)| {
                let len = substring.len();
                if string.len() >= len && &&string[..len] == substring {
                    let mut indices = indices.clone();
                    indices.push(index);

                    composable_from_substrings_helper(indices, &string[len..], substrings)
                } else {
                    None
                }
            })
    }

    fn dust_collected(program: &str, routine: &str) -> Result<isize> {
        let routine = routine
            .bytes()
            .map(|byte| byte as isize)
            .collect::<Vec<_>>();

        let mut intcode = program.parse::<Intcode>()?;
        intcode.set(0, 2);
        intcode.input_array.extend(routine);
        intcode.run()?;

        intcode
            .output_array
            .last()
            .copied()
            .context("Cannot get total dust collected")
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_1() {
            let input = r"..#..........
..#..........
#######...###
#.#...#...#.#
#############
..#...#...#..
..#####...^..";

            assert_eq!(sum_alignment_parameters(input).unwrap(), 76);
        }

        #[test]
        fn test_2_a() {
            let input = r"#######...#####
#.....#...#...#
#.....#...#...#
......#...#...#
......#...###.#
......#.....#.#
^########...#.#
......#.#...#.#
......#########
........#...#..
....#########..
....#...#......
....#...#......
....#...#......
....#####......";

            assert_eq!(
                trace_path(input).unwrap(),
                [
                    Movement::Right,
                    Movement::Forward(8),
                    Movement::Right,
                    Movement::Forward(8),
                    Movement::Right,
                    Movement::Forward(4),
                    Movement::Right,
                    Movement::Forward(4),
                    Movement::Right,
                    Movement::Forward(8),
                    Movement::Left,
                    Movement::Forward(6),
                    Movement::Left,
                    Movement::Forward(2),
                    Movement::Right,
                    Movement::Forward(4),
                    Movement::Right,
                    Movement::Forward(4),
                    Movement::Right,
                    Movement::Forward(8),
                    Movement::Right,
                    Movement::Forward(8),
                    Movement::Right,
                    Movement::Forward(8),
                    Movement::Left,
                    Movement::Forward(6),
                    Movement::Left,
                    Movement::Forward(2)
                ]
            );
        }

        #[test]
        fn test_2_b() {
            let movement = vec![
                Movement::Right,
                Movement::Forward(8),
                Movement::Right,
                Movement::Forward(8),
                Movement::Right,
                Movement::Forward(4),
                Movement::Right,
                Movement::Forward(4),
                Movement::Right,
                Movement::Forward(8),
                Movement::Left,
                Movement::Forward(6),
                Movement::Left,
                Movement::Forward(2),
                Movement::Right,
                Movement::Forward(4),
                Movement::Right,
                Movement::Forward(4),
                Movement::Right,
                Movement::Forward(8),
                Movement::Right,
                Movement::Forward(8),
                Movement::Right,
                Movement::Forward(8),
                Movement::Left,
                Movement::Forward(6),
                Movement::Left,
                Movement::Forward(2),
            ];

            let a = &movement[0..4];
            let b = &movement[4..10];
            let c = &movement[10..14];

            let repeated_substrings = repeated_substrings(&movement);
            assert!(repeated_substrings.contains(&a));
            assert!(repeated_substrings.contains(&b));
            assert!(repeated_substrings.contains(&c));

            assert_eq!(
                composable_from_substrings(&movement, &[a, b, c]).unwrap(),
                [0, 1, 2, 1, 0, 2]
            );
        }
    }
}
