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

    use anyhow::{Context, Result, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        password(input, MapShape::Input, BoardType::Wraparound)
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        // Now that we know the map has a particular shape, it is easier to represent a position as
        // (cube_face, row, col) and a state as {pos, direction}. For the example:
        //           +---+
        //           | 0 |
        //   +---+---+---+
        //   | 1 | 2 | 3 |
        //   +---+---+---+---+
        //           | 4 | 5 |
        //           +---+---+
        //
        // Unfortunately the layout of the cube faces is not the same between the example and the
        // input:
        //       +---+---+
        //       | 0 | 1 |
        //       +---+---+
        //       | 2 |
        //   +---+---+
        //   | 3 | 4 |
        //   +---+---+
        //   | 5 |
        //   +---+

        password(input, MapShape::Input, BoardType::Cube)
    }

    enum MapShape {
        Input,

        #[allow(dead_code)]
        Example,
    }

    enum BoardType {
        Wraparound,
        Cube,
    }

    fn password(input: &str, map_shape: MapShape, board_type: BoardType) -> Result<usize> {
        let (board, instructions) =
            parse_input_into_board_and_instructions(input, map_shape, board_type)?;

        let mut state = new_state(&board)?;

        instructions
            .iter()
            .for_each(|instruction| apply_instruction(&mut state, instruction, &board));

        calculate_password(&state, &board).context("Cannot calculate password")
    }

    enum Instruction {
        Forward(u32),
        TurnLeft,
        TurnRight,
    }

    /// Represents a direction in the original flat map.
    #[repr(usize)]
    #[derive(Clone, Copy)]
    enum Direction {
        Right = 0,
        Down,
        Left,
        Up,
    }

    #[derive(Eq, Hash, PartialEq)]
    struct Pos {
        face: usize,
        row: usize,
        col: usize,
    }

    /// Represents a transition from one [Face] to another.
    ///
    /// Note that this only makes sense when used in conjunction with the "from" face and the "from"
    /// direction. See [Face::transitions].
    struct Transition {
        /// The destination [Face].
        to_face: usize,

        /// The new [Direction] *after* entering [Transition::to_face].
        to_direction: Direction,
    }

    /// Represents a face on a cube.
    struct Face {
        /// The [Transition]s to other [Face]s, indexed by [Direction].
        transitions: [Transition; 4],

        /// The row offset on the original flat map.
        row_offset: usize,

        /// The col offset on the original flat map.
        col_offset: usize,
    }

    /// Represents a map that folds into a cube.
    struct Board {
        /// The [Face]s of the cube.
        faces: [Face; 6],

        /// The length of one side of the cube.
        size: usize,

        /// The set of [Pos]s that are walls.
        walls: HashSet<Pos>,
    }

    impl Board {
        fn try_new(input: &str, map_shape: MapShape, board_type: BoardType) -> Result<Self> {
            let (faces, size) = match (map_shape, board_type) {
                (MapShape::Input, BoardType::Wraparound) => (
                    // Map:
                    //       +---+---+
                    //       | 0↑| 1↑|
                    //       +---+---+
                    //       | 2↑|
                    //   +---+---+      ↑→↓← = original direction on flat map
                    //   | 3↑| 4↑|
                    //   +---+---+
                    //   | 5↑|
                    //   +---+
                    //
                    // Wraparound faces:
                    //       +---+          +---+          +---+
                    //       | 4↑|          | 1↑|          | 0↑|
                    //   +---+---+---+  +---+---+---+  +---+---+---+
                    //   | 1↑| 0↑| 1↑|  | 0↑| 1↑| 0↑|  | 2↑| 2↑| 2↑|
                    //   +---+---+---+  +---+---+---+  +---+---+---+
                    //       | 2↑|          | 1↑|          | 4↑|
                    //       +---+          +---+          +---+
                    //
                    //       +---+          +---+          +---+
                    //       | 5↑|          | 2↑|          | 3↑|
                    //   +---+---+---+  +---+---+---+  +---+---+---+
                    //   | 4↑| 3↑| 4↑|  | 3↑| 4↑| 3↑|  | 5↑| 5↑| 5↑|
                    //   +---+---+---+  +---+---+---+  +---+---+---+
                    //       | 5↑|          | 0↑|          | 3↑|
                    //       +---+          +---+          +---+
                    [
                        Face {
                            transitions: [
                                Transition {
                                    to_face: 1,
                                    to_direction: Direction::Right,
                                },
                                Transition {
                                    to_face: 2,
                                    to_direction: Direction::Down,
                                },
                                Transition {
                                    to_face: 1,
                                    to_direction: Direction::Left,
                                },
                                Transition {
                                    to_face: 4,
                                    to_direction: Direction::Up,
                                },
                            ],
                            row_offset: 0,
                            col_offset: 50,
                        },
                        Face {
                            transitions: [
                                Transition {
                                    to_face: 0,
                                    to_direction: Direction::Right,
                                },
                                Transition {
                                    to_face: 1,
                                    to_direction: Direction::Down,
                                },
                                Transition {
                                    to_face: 0,
                                    to_direction: Direction::Left,
                                },
                                Transition {
                                    to_face: 1,
                                    to_direction: Direction::Up,
                                },
                            ],
                            row_offset: 0,
                            col_offset: 100,
                        },
                        Face {
                            transitions: [
                                Transition {
                                    to_face: 2,
                                    to_direction: Direction::Right,
                                },
                                Transition {
                                    to_face: 4,
                                    to_direction: Direction::Down,
                                },
                                Transition {
                                    to_face: 2,
                                    to_direction: Direction::Left,
                                },
                                Transition {
                                    to_face: 0,
                                    to_direction: Direction::Up,
                                },
                            ],
                            row_offset: 50,
                            col_offset: 50,
                        },
                        Face {
                            transitions: [
                                Transition {
                                    to_face: 4,
                                    to_direction: Direction::Right,
                                },
                                Transition {
                                    to_face: 5,
                                    to_direction: Direction::Down,
                                },
                                Transition {
                                    to_face: 4,
                                    to_direction: Direction::Left,
                                },
                                Transition {
                                    to_face: 5,
                                    to_direction: Direction::Up,
                                },
                            ],
                            row_offset: 100,
                            col_offset: 0,
                        },
                        Face {
                            transitions: [
                                Transition {
                                    to_face: 3,
                                    to_direction: Direction::Right,
                                },
                                Transition {
                                    to_face: 0,
                                    to_direction: Direction::Down,
                                },
                                Transition {
                                    to_face: 3,
                                    to_direction: Direction::Left,
                                },
                                Transition {
                                    to_face: 2,
                                    to_direction: Direction::Up,
                                },
                            ],
                            row_offset: 100,
                            col_offset: 50,
                        },
                        Face {
                            transitions: [
                                Transition {
                                    to_face: 5,
                                    to_direction: Direction::Right,
                                },
                                Transition {
                                    to_face: 3,
                                    to_direction: Direction::Down,
                                },
                                Transition {
                                    to_face: 5,
                                    to_direction: Direction::Left,
                                },
                                Transition {
                                    to_face: 3,
                                    to_direction: Direction::Up,
                                },
                            ],
                            row_offset: 150,
                            col_offset: 0,
                        },
                    ],
                    50,
                ),
                (MapShape::Input, BoardType::Cube) => (
                    // Map:
                    //       +---+---+
                    //       | 0↑| 1↑|
                    //       +---+---+
                    //       | 2↑|
                    //   +---+---+      ↑→↓← = original direction on flat map
                    //   | 3↑| 4↑|
                    //   +---+---+
                    //   | 5↑|
                    //   +---+
                    //
                    // Wraparound faces:
                    //       +---+          +---+          +---+
                    //       | 5←|          | 5↑|          | 0↑|
                    //   +---+---+---+  +---+---+---+  +---+---+---+
                    //   | 3↓| 0↑| 1↑|  | 0↑| 1↑| 4↓|  | 3→| 2↑| 1→|
                    //   +---+---+---+  +---+---+---+  +---+---+---+
                    //       | 2↑|          | 2←|          | 4↑|
                    //       +---+          +---+          +---+
                    //
                    //       +---+          +---+          +---+
                    //       | 2←|          | 2↑|          | 3↑|
                    //   +---+---+---+  +---+---+---+  +---+---+---+
                    //   | 0↓| 3↑| 4↑|  | 3↑| 4↑| 1↓|  | 0→| 5↑| 4→|
                    //   +---+---+---+  +---+---+---+  +---+---+---+
                    //       | 5↑|          | 5←|          | 1↑|
                    //       +---+          +---+          +---+
                    [
                        Face {
                            transitions: [
                                Transition {
                                    to_face: 1,
                                    to_direction: Direction::Right,
                                },
                                Transition {
                                    to_face: 2,
                                    to_direction: Direction::Down,
                                },
                                Transition {
                                    to_face: 3,
                                    to_direction: Direction::Right,
                                },
                                Transition {
                                    to_face: 5,
                                    to_direction: Direction::Right,
                                },
                            ],
                            row_offset: 0,
                            col_offset: 50,
                        },
                        Face {
                            transitions: [
                                Transition {
                                    to_face: 4,
                                    to_direction: Direction::Left,
                                },
                                Transition {
                                    to_face: 2,
                                    to_direction: Direction::Left,
                                },
                                Transition {
                                    to_face: 0,
                                    to_direction: Direction::Left,
                                },
                                Transition {
                                    to_face: 5,
                                    to_direction: Direction::Up,
                                },
                            ],
                            row_offset: 0,
                            col_offset: 100,
                        },
                        Face {
                            transitions: [
                                Transition {
                                    to_face: 1,
                                    to_direction: Direction::Up,
                                },
                                Transition {
                                    to_face: 4,
                                    to_direction: Direction::Down,
                                },
                                Transition {
                                    to_face: 3,
                                    to_direction: Direction::Down,
                                },
                                Transition {
                                    to_face: 0,
                                    to_direction: Direction::Up,
                                },
                            ],
                            row_offset: 50,
                            col_offset: 50,
                        },
                        Face {
                            transitions: [
                                Transition {
                                    to_face: 4,
                                    to_direction: Direction::Right,
                                },
                                Transition {
                                    to_face: 5,
                                    to_direction: Direction::Down,
                                },
                                Transition {
                                    to_face: 0,
                                    to_direction: Direction::Right,
                                },
                                Transition {
                                    to_face: 2,
                                    to_direction: Direction::Right,
                                },
                            ],
                            row_offset: 100,
                            col_offset: 0,
                        },
                        Face {
                            transitions: [
                                Transition {
                                    to_face: 1,
                                    to_direction: Direction::Left,
                                },
                                Transition {
                                    to_face: 5,
                                    to_direction: Direction::Left,
                                },
                                Transition {
                                    to_face: 3,
                                    to_direction: Direction::Left,
                                },
                                Transition {
                                    to_face: 2,
                                    to_direction: Direction::Up,
                                },
                            ],
                            row_offset: 100,
                            col_offset: 50,
                        },
                        Face {
                            transitions: [
                                Transition {
                                    to_face: 4,
                                    to_direction: Direction::Up,
                                },
                                Transition {
                                    to_face: 1,
                                    to_direction: Direction::Down,
                                },
                                Transition {
                                    to_face: 0,
                                    to_direction: Direction::Down,
                                },
                                Transition {
                                    to_face: 3,
                                    to_direction: Direction::Up,
                                },
                            ],
                            row_offset: 150,
                            col_offset: 0,
                        },
                    ],
                    50,
                ),
                (MapShape::Example, BoardType::Wraparound) => (
                    // Map:
                    //           +---+
                    //           | 0↑|
                    //   +---+---+---+
                    //   | 1↑| 2↑| 3↑|      ↑→↓← = original direction on flat map
                    //   +---+---+---+---+
                    //           | 4↑| 5↑|
                    //           +---+---+
                    //
                    // Wraparound faces:
                    //       +---+          +---+          +---+
                    //       | 4↑|          | 1↑|          | 2↑|
                    //   +---+---+---+  +---+---+---+  +---+---+---+
                    //   | 0↑| 0↑| 0↑|  | 3↑| 1↑| 2↑|  | 1↑| 2↑| 3↑|
                    //   +---+---+---+  +---+---+---+  +---+---+---+
                    //       | 3↑|          | 1↑|          | 2↑|
                    //       +---+          +---+          +---+
                    //
                    //       +---+          +---+          +---+
                    //       | 0↑|          | 3↑|          | 5↑|
                    //   +---+---+---+  +---+---+---+  +---+---+---+
                    //   | 2↑| 3↑| 1↑|  | 5↑| 4↑| 5↑|  | 4↑| 5↑| 4↑|
                    //   +---+---+---+  +---+---+---+  +---+---+---+
                    //       | 4↑|          | 0↑|          | 5↑|
                    //       +---+          +---+          +---+
                    [
                        Face {
                            transitions: [
                                Transition {
                                    to_face: 0,
                                    to_direction: Direction::Right,
                                },
                                Transition {
                                    to_face: 3,
                                    to_direction: Direction::Down,
                                },
                                Transition {
                                    to_face: 0,
                                    to_direction: Direction::Left,
                                },
                                Transition {
                                    to_face: 4,
                                    to_direction: Direction::Up,
                                },
                            ],
                            row_offset: 0,
                            col_offset: 8,
                        },
                        Face {
                            transitions: [
                                Transition {
                                    to_face: 2,
                                    to_direction: Direction::Right,
                                },
                                Transition {
                                    to_face: 1,
                                    to_direction: Direction::Down,
                                },
                                Transition {
                                    to_face: 3,
                                    to_direction: Direction::Left,
                                },
                                Transition {
                                    to_face: 1,
                                    to_direction: Direction::Up,
                                },
                            ],
                            row_offset: 4,
                            col_offset: 0,
                        },
                        Face {
                            transitions: [
                                Transition {
                                    to_face: 3,
                                    to_direction: Direction::Right,
                                },
                                Transition {
                                    to_face: 2,
                                    to_direction: Direction::Down,
                                },
                                Transition {
                                    to_face: 1,
                                    to_direction: Direction::Left,
                                },
                                Transition {
                                    to_face: 2,
                                    to_direction: Direction::Up,
                                },
                            ],
                            row_offset: 4,
                            col_offset: 4,
                        },
                        Face {
                            transitions: [
                                Transition {
                                    to_face: 1,
                                    to_direction: Direction::Right,
                                },
                                Transition {
                                    to_face: 4,
                                    to_direction: Direction::Down,
                                },
                                Transition {
                                    to_face: 2,
                                    to_direction: Direction::Left,
                                },
                                Transition {
                                    to_face: 0,
                                    to_direction: Direction::Up,
                                },
                            ],
                            row_offset: 4,
                            col_offset: 8,
                        },
                        Face {
                            transitions: [
                                Transition {
                                    to_face: 5,
                                    to_direction: Direction::Right,
                                },
                                Transition {
                                    to_face: 0,
                                    to_direction: Direction::Down,
                                },
                                Transition {
                                    to_face: 5,
                                    to_direction: Direction::Left,
                                },
                                Transition {
                                    to_face: 3,
                                    to_direction: Direction::Up,
                                },
                            ],
                            row_offset: 8,
                            col_offset: 8,
                        },
                        Face {
                            transitions: [
                                Transition {
                                    to_face: 4,
                                    to_direction: Direction::Right,
                                },
                                Transition {
                                    to_face: 5,
                                    to_direction: Direction::Down,
                                },
                                Transition {
                                    to_face: 4,
                                    to_direction: Direction::Left,
                                },
                                Transition {
                                    to_face: 5,
                                    to_direction: Direction::Up,
                                },
                            ],
                            row_offset: 8,
                            col_offset: 12,
                        },
                    ],
                    4,
                ),
                (MapShape::Example, BoardType::Cube) => (
                    // Map:
                    //           +---+
                    //           | 0↑|
                    //   +---+---+---+
                    //   | 1↑| 2↑| 3↑|      ↑→↓← = original direction on flat map
                    //   +---+---+---+---+
                    //           | 4↑| 5↑|
                    //           +---+---+
                    //
                    // Cube faces:
                    //       +---+          +---+          +---+
                    //       | 1↓|          | 0↓|          | 0←|
                    //   +---+---+---+  +---+---+---+  +---+---+---+
                    //   | 2→| 0↑| 5↓|  | 5←| 1↑| 2↑|  | 1↑| 2↑| 3↑|
                    //   +---+---+---+  +---+---+---+  +---+---+---+
                    //       | 3↑|          | 4↓|          | 4→|
                    //       +---+          +---+          +---+
                    //
                    //       +---+          +---+          +---+
                    //       | 0↑|          | 3↑|          | 3→|
                    //   +---+---+---+  +---+---+---+  +---+---+---+
                    //   | 2↑| 3↑| 5←|  | 2←| 4↑| 5↑|  | 4↑| 5↑| 0↓|
                    //   +---+---+---+  +---+---+---+  +---+---+---+
                    //       | 4↑|          | 1↓|          | 1→|
                    //       +---+          +---+          +---+
                    [
                        Face {
                            transitions: [
                                Transition {
                                    to_face: 5,
                                    to_direction: Direction::Left,
                                },
                                Transition {
                                    to_face: 3,
                                    to_direction: Direction::Down,
                                },
                                Transition {
                                    to_face: 2,
                                    to_direction: Direction::Down,
                                },
                                Transition {
                                    to_face: 1,
                                    to_direction: Direction::Down,
                                },
                            ],
                            row_offset: 0,
                            col_offset: 8,
                        },
                        Face {
                            transitions: [
                                Transition {
                                    to_face: 2,
                                    to_direction: Direction::Right,
                                },
                                Transition {
                                    to_face: 4,
                                    to_direction: Direction::Up,
                                },
                                Transition {
                                    to_face: 5,
                                    to_direction: Direction::Up,
                                },
                                Transition {
                                    to_face: 0,
                                    to_direction: Direction::Down,
                                },
                            ],
                            row_offset: 4,
                            col_offset: 0,
                        },
                        Face {
                            transitions: [
                                Transition {
                                    to_face: 3,
                                    to_direction: Direction::Right,
                                },
                                Transition {
                                    to_face: 4,
                                    to_direction: Direction::Right,
                                },
                                Transition {
                                    to_face: 1,
                                    to_direction: Direction::Left,
                                },
                                Transition {
                                    to_face: 0,
                                    to_direction: Direction::Right,
                                },
                            ],
                            row_offset: 4,
                            col_offset: 4,
                        },
                        Face {
                            transitions: [
                                Transition {
                                    to_face: 5,
                                    to_direction: Direction::Down,
                                },
                                Transition {
                                    to_face: 4,
                                    to_direction: Direction::Down,
                                },
                                Transition {
                                    to_face: 2,
                                    to_direction: Direction::Left,
                                },
                                Transition {
                                    to_face: 0,
                                    to_direction: Direction::Up,
                                },
                            ],
                            row_offset: 4,
                            col_offset: 8,
                        },
                        Face {
                            transitions: [
                                Transition {
                                    to_face: 5,
                                    to_direction: Direction::Right,
                                },
                                Transition {
                                    to_face: 1,
                                    to_direction: Direction::Up,
                                },
                                Transition {
                                    to_face: 2,
                                    to_direction: Direction::Up,
                                },
                                Transition {
                                    to_face: 3,
                                    to_direction: Direction::Up,
                                },
                            ],
                            row_offset: 8,
                            col_offset: 8,
                        },
                        Face {
                            transitions: [
                                Transition {
                                    to_face: 0,
                                    to_direction: Direction::Left,
                                },
                                Transition {
                                    to_face: 1,
                                    to_direction: Direction::Right,
                                },
                                Transition {
                                    to_face: 4,
                                    to_direction: Direction::Left,
                                },
                                Transition {
                                    to_face: 3,
                                    to_direction: Direction::Left,
                                },
                            ],
                            row_offset: 8,
                            col_offset: 12,
                        },
                    ],
                    4,
                ),
            };

            // The ranges of rows and cols for each face on the flat map.
            let face_ranges = faces
                .iter()
                .map(|face| {
                    (
                        face.row_offset..face.row_offset + size,
                        face.col_offset..face.col_offset + size,
                    )
                })
                .collect::<Vec<_>>();

            let mut walls = HashSet::new();

            for (row, line) in input.lines().enumerate() {
                for (col, ch) in line.char_indices() {
                    match ch {
                        ' ' | '.' => {}
                        '#' => {
                            let Some(face) =
                                face_ranges.iter().position(|(row_range, col_range)| {
                                    row_range.contains(&row) && col_range.contains(&col)
                                })
                            else {
                                bail!("Cannot determine face for: ({}, {})", row, col);
                            };

                            let Some((row_offset, col_offset)) = faces
                                .get(face)
                                .map(|face| (face.row_offset, face.col_offset))
                            else {
                                bail!("Cannot retrieve row and col offsets for face: {}", face);
                            };

                            let Some(row) = row.checked_sub(row_offset) else {
                                bail!(
                                    "Row is out of bound (row: {}, row_offset: {})",
                                    row,
                                    row_offset
                                );
                            };
                            let Some(col) = col.checked_sub(col_offset) else {
                                bail!(
                                    "Col is out of bound (col: {}, col_offset: {})",
                                    col,
                                    col_offset
                                );
                            };

                            walls.insert(Pos { face, row, col });
                        }
                        _ => bail!("Invaild tile: {}", ch),
                    }
                }
            }

            Ok(Self { faces, size, walls })
        }
    }

    fn parse_input_into_board_and_instructions(
        input: &str,
        map_shape: MapShape,
        board_type: BoardType,
    ) -> Result<(Board, Vec<Instruction>)> {
        let Some((board, path)) = input.split_once("\n\n") else {
            bail!("Cannot split input into board and path: {}", input);
        };

        let board = Board::try_new(board, map_shape, board_type)?;

        let mut instructions = Vec::new();

        for ch in path.chars() {
            match ch {
                'L' => instructions.push(Instruction::TurnLeft),
                'R' => instructions.push(Instruction::TurnRight),
                ch if ch.is_ascii_digit() => {
                    let Some(steps) = ch.to_digit(10) else {
                        bail!("Cannot convert to digit: {}", ch);
                    };

                    if let Some(&Instruction::Forward(higher_order_steps)) = instructions.last() {
                        instructions.pop();
                        instructions.push(Instruction::Forward(higher_order_steps * 10 + steps));
                    } else {
                        instructions.push(Instruction::Forward(steps));
                    }
                }
                _ => bail!("Invalid instruction: {}", ch),
            }
        }

        Ok((board, instructions))
    }

    struct State {
        pos: Pos,
        direction: Direction,
    }

    fn new_state(board: &Board) -> Result<State> {
        let Some(col) = (0..board.size).find(|col| {
            !board.walls.contains(&Pos {
                face: 0,
                row: 0,
                col: *col,
            })
        }) else {
            bail!("Cannot find top-left open space")
        };

        Ok(State {
            pos: Pos {
                face: 0,
                row: 0,
                col,
            },
            direction: Direction::Right,
        })
    }

    fn apply_instruction(state: &mut State, instruction: &Instruction, board: &Board) {
        match instruction {
            Instruction::Forward(steps) => {
                for _ in 0..*steps {
                    if !step_forward(state, board) {
                        break;
                    }
                }
            }
            Instruction::TurnLeft => {
                state.direction = match state.direction {
                    Direction::Right => Direction::Up,
                    Direction::Down => Direction::Right,
                    Direction::Left => Direction::Down,
                    Direction::Up => Direction::Left,
                };
            }
            Instruction::TurnRight => {
                state.direction = match state.direction {
                    Direction::Right => Direction::Down,
                    Direction::Down => Direction::Left,
                    Direction::Left => Direction::Up,
                    Direction::Up => Direction::Right,
                };
            }
        }
    }

    /// Moves the given [State::pos] by 1 step in the [State::direction].
    ///
    /// Returns true if state is modified. If the return value is false, it could mean that movement
    /// is obstructed by a wall, or that some other unexpected error has occurred.
    fn step_forward(state: &mut State, board: &Board) -> bool {
        let State {
            pos: Pos { face: _, row, col },
            direction,
        } = *state;

        let Some(next_state): Option<State> = (match state.direction {
            Direction::Right => (col + 1 < board.size)
                .then(|| State {
                    pos: Pos {
                        col: col + 1,
                        ..state.pos
                    },
                    direction,
                })
                .or_else(|| apply_transition(state, board)),
            Direction::Down => (row + 1 < board.size)
                .then(|| State {
                    pos: Pos {
                        row: row + 1,
                        ..state.pos
                    },
                    direction,
                })
                .or_else(|| apply_transition(state, board)),
            Direction::Left => (col > 0)
                .then(|| State {
                    pos: Pos {
                        col: col - 1,
                        ..state.pos
                    },
                    direction,
                })
                .or_else(|| apply_transition(state, board)),
            Direction::Up => (row > 0)
                .then(|| State {
                    pos: Pos {
                        row: row - 1,
                        ..state.pos
                    },
                    direction,
                })
                .or_else(|| apply_transition(state, board)),
        }) else {
            return false;
        };

        if board.walls.contains(&next_state.pos) {
            return false;
        }

        *state = next_state;

        true
    }

    /// Moves the given [State] from one [Face] to the next, based on [State::direction].
    ///
    /// It is assumed that [State::pos] is at the boundary of the current Face, ready to enter the
    /// next Face. Does not consider whether the new [State::pos] is a wall.
    fn apply_transition(state: &State, board: &Board) -> Option<State> {
        let State {
            pos:
                Pos {
                    face: _face,
                    row,
                    col,
                },
            direction,
        } = *state;

        let Transition {
            to_face,
            to_direction,
        } = *board
            .faces
            .get(state.pos.face)
            .and_then(|face| face.transitions.get(state.direction as usize))?;

        let last = board.size.checked_sub(1)?;

        match (direction, to_direction) {
            (Direction::Right, Direction::Right) => Some(State {
                pos: Pos {
                    face: to_face,
                    row,
                    col: 0,
                },
                direction: to_direction,
            }),
            (Direction::Right, Direction::Down) => Some(State {
                pos: Pos {
                    face: to_face,
                    row: 0,
                    col: last.checked_sub(row)?,
                },
                direction: to_direction,
            }),
            (Direction::Right, Direction::Left) => Some(State {
                pos: Pos {
                    face: to_face,
                    row: last.checked_sub(row)?,
                    col: last,
                },
                direction: to_direction,
            }),
            (Direction::Right, Direction::Up) => Some(State {
                pos: Pos {
                    face: to_face,
                    row: last,
                    col: row,
                },
                direction: to_direction,
            }),
            (Direction::Down, Direction::Right) => Some(State {
                pos: Pos {
                    face: to_face,
                    row: last.checked_sub(col)?,
                    col: 0,
                },
                direction: to_direction,
            }),
            (Direction::Down, Direction::Down) => Some(State {
                pos: Pos {
                    face: to_face,
                    row: 0,
                    col,
                },
                direction: to_direction,
            }),
            (Direction::Down, Direction::Left) => Some(State {
                pos: Pos {
                    face: to_face,
                    row: col,
                    col: last,
                },
                direction: to_direction,
            }),
            (Direction::Down, Direction::Up) => Some(State {
                pos: Pos {
                    face: to_face,
                    row: last,
                    col: last.checked_sub(col)?,
                },
                direction: to_direction,
            }),
            (Direction::Left, Direction::Right) => Some(State {
                pos: Pos {
                    face: to_face,
                    row: last.checked_sub(row)?,
                    col: 0,
                },
                direction: to_direction,
            }),
            (Direction::Left, Direction::Down) => Some(State {
                pos: Pos {
                    face: to_face,
                    row: 0,
                    col: row,
                },
                direction: to_direction,
            }),
            (Direction::Left, Direction::Left) => Some(State {
                pos: Pos {
                    face: to_face,
                    row,
                    col: last,
                },
                direction: to_direction,
            }),
            (Direction::Left, Direction::Up) => Some(State {
                pos: Pos {
                    face: to_face,
                    row: last,
                    col: last.checked_sub(row)?,
                },
                direction: to_direction,
            }),
            (Direction::Up, Direction::Right) => Some(State {
                pos: Pos {
                    face: to_face,
                    row: col,
                    col: 0,
                },
                direction: to_direction,
            }),
            (Direction::Up, Direction::Down) => Some(State {
                pos: Pos {
                    face: to_face,
                    row: 0,
                    col: last.checked_sub(col)?,
                },
                direction: to_direction,
            }),
            (Direction::Up, Direction::Left) => Some(State {
                pos: Pos {
                    face: to_face,
                    row: last.checked_sub(col)?,
                    col: last,
                },
                direction: to_direction,
            }),
            (Direction::Up, Direction::Up) => Some(State {
                pos: Pos {
                    face: to_face,
                    row: last,
                    col,
                },
                direction: to_direction,
            }),
        }
    }

    fn calculate_password(state: &State, board: &Board) -> Option<usize> {
        board
            .faces
            .get(state.pos.face)
            .map(|face| {
                (
                    state.pos.row + face.row_offset,
                    state.pos.col + face.col_offset,
                )
            })
            .map(|(row, col)| 1000 * (row + 1) + 4 * (col + 1) + state.direction as usize)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"        ...#
        .#..
        #...
        ....
...#.......#
........#...
..#....#....
..........#.
        ...#....
        .....#..
        .#......
        ......#.

10R5L5R10L4R5L5";

        #[test]
        fn example_1() {
            assert_eq!(
                password(INPUT, MapShape::Example, BoardType::Wraparound).unwrap(),
                6032
            );
        }

        #[test]
        fn example_2() {
            assert_eq!(
                password(INPUT, MapShape::Example, BoardType::Cube).unwrap(),
                5031
            );
        }
    }
}
