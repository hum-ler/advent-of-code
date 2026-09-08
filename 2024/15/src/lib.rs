use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Ok, Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let mut warehouse = input.parse::<Warehouse>()?;

        warehouse.execute_all();

        Ok(warehouse.gps_sum())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let mut warehouse = convert_input_to_wide_input(input).parse::<Warehouse>()?;

        warehouse.execute_all();

        Ok(warehouse.gps_sum())
    }

    /// (row, col)
    type Pos = (usize, usize);

    #[derive(Clone, Copy)]
    enum Direction {
        Up,
        Right,
        Down,
        Left,
    }

    impl TryFrom<char> for Direction {
        type Error = anyhow::Error;

        fn try_from(value: char) -> std::result::Result<Self, Self::Error> {
            match value {
                '^' => Ok(Self::Up),
                '>' => Ok(Self::Right),
                'v' => Ok(Self::Down),
                '<' => Ok(Self::Left),
                _ => Err(anyhow!("Invalid direction: {}", value)),
            }
        }
    }

    impl Direction {
        /// Gets the next [Pos] from `pos` in the [Direction].
        ///
        /// Panics if the coordinates are OOB.
        fn unchecked_move(&self, pos: Pos) -> Pos {
            let (row, col) = pos;

            match self {
                Self::Up => (row - 1, col),
                Self::Right => (row, col + 1),
                Self::Down => (row + 1, col),
                Self::Left => (row, col - 1),
            }
        }
    }

    #[derive(Clone, Copy)]
    enum Tile {
        Empty,
        Wall,
        Box,
        Robot,
        WideBoxLeft,
        WideBoxRight,
    }

    impl TryFrom<char> for Tile {
        type Error = anyhow::Error;

        fn try_from(value: char) -> std::result::Result<Self, Self::Error> {
            match value {
                '.' => Ok(Self::Empty),
                '#' => Ok(Self::Wall),
                'O' => Ok(Self::Box),
                '@' => Ok(Self::Robot),
                '[' => Ok(Self::WideBoxLeft),
                ']' => Ok(Self::WideBoxRight),
                _ => Err(anyhow!("Invalid tile: {}", value)),
            }
        }
    }

    struct Warehouse {
        tiles: Vec<Vec<Tile>>,
        robot: Pos,

        /// *Stack* of [Direction]s.
        ///
        /// The last [Direction] in the list is the first instruction.
        instructions: Vec<Direction>,
    }

    impl std::str::FromStr for Warehouse {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((map, instructions)) = s.split_once("\n\n") else {
                bail!("Cannot split input into map and instructions: {}", s);
            };

            let mut tiles = map
                .lines()
                .map(|line| line.chars().map(Tile::try_from).collect::<Result<Vec<_>>>())
                .collect::<Result<Vec<_>>>()?;

            let Some(robot) = tiles.iter().enumerate().find_map(|(row, tiles)| {
                tiles
                    .iter()
                    .position(|tile| matches!(tile, Tile::Robot))
                    .map(|col| (row, col))
            }) else {
                bail!("Cannot find robot position");
            };

            // Remove the robot tile as we are already tracking the robot position separately.
            tiles[robot.0][robot.1] = Tile::Empty;

            let instructions = instructions
                .chars()
                .rev()
                .filter(|ch| !ch.is_control())
                .map(Direction::try_from)
                .collect::<Result<Vec<_>>>()?;

            Ok(Self {
                tiles,
                robot,
                instructions,
            })
        }
    }

    impl Warehouse {
        /// Executes all robot move instructions.
        fn execute_all(&mut self) {
            while !self.instructions.is_empty() {
                self.execute();
            }
        }

        /// Executes a single robot move instruction.
        fn execute(&mut self) {
            if let Some(direction) = self.instructions.pop()
                && self.can_move(self.robot, direction)
            {
                self.do_move(self.robot, direction);

                self.robot = direction.unchecked_move(self.robot);
            }
        }

        /// Checks whether the [Tile] at `pos` can move in the given [Direction].
        ///
        /// A move in this context is actually a swap.
        fn can_move(&self, pos: Pos, direction: Direction) -> bool {
            let (row, col) = pos;

            if matches!(
                self.tiles.get(row).and_then(|row| row.get(col)),
                None | Some(Tile::Wall)
            ) {
                return false;
            }

            let (target_row, target_col) = direction.unchecked_move(pos);

            match (self.tiles[target_row][target_col], direction) {
                (Tile::Empty, _) => true,
                (Tile::Wall | Tile::Robot, _) => false,

                // Boxes need to cascade.
                (Tile::Box, _)
                | (Tile::WideBoxLeft | Tile::WideBoxRight, Direction::Left | Direction::Right) => {
                    self.can_move((target_row, target_col), direction)
                }
                (Tile::WideBoxLeft, _) => {
                    self.can_move((target_row, target_col), direction)
                        && self.can_move((target_row, target_col + 1), direction)
                }
                (Tile::WideBoxRight, _) => {
                    self.can_move((target_row, target_col), direction)
                        && self.can_move((target_row, target_col - 1), direction)
                }
            }
        }

        /// Moves the [Tile] at `pos` in the given [Direction].
        ///
        /// A move in this context is actually a swap.
        ///
        /// This method implicitly trusts that a move is possible. Always perform a [Self::can_move]
        /// to inspect the conditions prior to calling this method.
        fn do_move(&mut self, pos: Pos, direction: Direction) {
            let (row, col) = pos;

            let Some(&tile) = self.tiles.get(row).and_then(|row| row.get(col)) else {
                return;
            };

            if matches!(tile, Tile::Wall) {
                return;
            }

            let (target_row, target_col) = direction.unchecked_move(pos);

            match (self.tiles[target_row][target_col], direction) {
                (Tile::Empty, _) => {
                    self.tiles[target_row][target_col] = tile;
                    self.tiles[row][col] = Tile::Empty;
                }
                (Tile::Wall | Tile::Robot, _) => {}

                // Boxes need to cascade.
                (Tile::Box, _)
                | (Tile::WideBoxLeft | Tile::WideBoxRight, Direction::Left | Direction::Right) => {
                    self.do_move((target_row, target_col), direction);

                    self.tiles[target_row][target_col] = tile;
                    self.tiles[row][col] = Tile::Empty;
                }
                (Tile::WideBoxLeft, _) => {
                    self.do_move((target_row, target_col + 1), direction);
                    self.do_move((target_row, target_col), direction);

                    self.tiles[target_row][target_col] = tile;
                    self.tiles[row][col] = Tile::Empty;
                }
                (Tile::WideBoxRight, _) => {
                    self.do_move((target_row, target_col - 1), direction);
                    self.do_move((target_row, target_col), direction);

                    self.tiles[target_row][target_col] = tile;
                    self.tiles[row][col] = Tile::Empty;
                }
            }
        }

        fn gps_sum(&self) -> usize {
            self.tiles
                .iter()
                .enumerate()
                .map(|(row, tiles)| {
                    tiles
                        .iter()
                        .enumerate()
                        .map(|(col, tile)| match tile {
                            Tile::Box | Tile::WideBoxLeft => row * 100 + col,
                            _ => 0,
                        })
                        .sum::<usize>()
                })
                .sum()
        }
    }

    fn convert_input_to_wide_input(input: &str) -> String {
        input
            .replace('#', "##")
            .replace('O', "[]")
            .replace('.', "..")
            .replace('@', "@.")
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "##########
#..O..O.O#
#......O.#
#.OO..O.O#
#..O@..O.#
#O#..O...#
#O..O..O.#
#.OO.O.OO#
#....O...#
##########

<vv>^<v^>v>^vv^v>v<>v^v<v<^vv<<<^><<><>>v<vvv<>^v^>^<<<><<v<<<v^vv^v>^
vvv<<^>^v^^><<>>><>^<<><^vv^^<>vvv<>><^^v>^>vv<>v<<<<v<^v>^<^^>>>^<v<v
><>vv>v^v^<>><>>>><^^>vv>v<^^^>>v^v^<^^>v^^>v^<^v>v<>>v^v^<v>v^^<^^vv<
<<v<^>>^^^^>>>v^<>vvv^><v<<<>^^^vv^<vvv>^>v<^^^^v<>^>vvvv><>>v^<<^^^^^
^><^><>>><>^^<<^^v>>><^<v>^<vv>>v>>>^v><>^v><<<<v>>v<v<v>vvv>^<><<>^><
^>><>^v<><^vvv<^^<><v<<<<<><^v<<<><<<^^<v<^^^><^>>^<v^><<<^>>^v<v^v<v^
>^>>^v>vv>^<<^v<>><<><<v<<v><>v<^vv<<<>^^v^>^^>>><<^v>>v^v><^^>>^<>vv^
<><^^>^^^<><vvvvv^v<v<<>^v<v>v<<^><<><<><<<^^<<<^<<>><<><^^^>^^<>^>v<>
^^>vv<^v^v<vv>^<><v<^v>^^^>>>^^vvv^>vvv<>>>^<^>>>>>^<<^v>^vvv<>^<><<v>
v^^>>><<^^<>>^v^<v^vv<>v^<<>^<^v^v><^<<<><<^<v><v<>vv>>v><v^<vv<>v^<<^";

        #[test]
        fn example_1_a() {
            let input = "########
#..O.O.#
##@.O..#
#...O..#
#.#.O..#
#...O..#
#......#
########

<^^>>>vv<v>>v<<";

            assert_eq!(part_1(input).unwrap(), 2028);
        }

        #[test]
        fn example_1_b() {
            assert_eq!(part_1(INPUT).unwrap(), 10092);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 9021);
        }
    }
}
