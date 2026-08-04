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

    use anyhow::{Context, Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let contraption = input.parse::<Contraption>()?;

        energised_tiles(
            Beam {
                pos: (0, 0),
                direction: Direction::Right,
            },
            &contraption,
        )
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let contraption = input.parse::<Contraption>()?;

        let energised_tiles = start_beams(contraption.size)
            .map(|start| energised_tiles(start, &contraption))
            .collect::<Result<Vec<_>>>()?;

        energised_tiles
            .into_iter()
            .max()
            .context("Cannot find max energised tiles")
    }

    enum Tile {
        EmptySpace,
        MirrorSlash,
        MirrorBackslash,
        SplitterVertical,
        SplitterHorizontal,
    }

    impl TryFrom<char> for Tile {
        type Error = anyhow::Error;

        fn try_from(value: char) -> std::result::Result<Self, Self::Error> {
            match value {
                '.' => Ok(Self::EmptySpace),
                '/' => Ok(Self::MirrorSlash),
                '\\' => Ok(Self::MirrorBackslash),
                '|' => Ok(Self::SplitterVertical),
                '-' => Ok(Self::SplitterHorizontal),
                _ => Err(anyhow!("Invalid tile: {}", value)),
            }
        }
    }

    struct Contraption {
        tiles: Vec<Vec<Tile>>,
        size: usize,
    }

    impl std::str::FromStr for Contraption {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let tiles = s
                .lines()
                .map(|line| line.chars().map(char::try_into).collect::<Result<Vec<_>>>())
                .collect::<Result<Vec<_>>>()?;

            let size = tiles.len();
            if !tiles.iter().all(|row| row.len() == size) {
                bail!("Input is not square");
            }

            Ok(Self { tiles, size })
        }
    }

    /// (row, col)
    type Pos = (usize, usize);

    #[derive(Clone, Copy, Eq, Hash, PartialEq)]
    enum Direction {
        Up,
        Right,
        Down,
        Left,
    }

    #[derive(Clone, Copy, Eq, Hash, PartialEq)]
    struct Beam {
        pos: Pos,
        direction: Direction,
    }

    fn energised_tiles(start: Beam, contraption: &Contraption) -> Result<usize> {
        let mut cache = Default::default();

        energised_tiles_helper(start, contraption, &mut cache)?;

        Ok(cache
            .into_iter()
            .map(|beam| beam.pos)
            .collect::<HashSet<_>>()
            .len())
    }

    fn energised_tiles_helper(
        beam: Beam,
        contraption: &Contraption,
        cache: &mut HashSet<Beam>,
    ) -> Result<()> {
        if !cache.insert(beam) {
            return Ok(());
        }

        let (row, col) = beam.pos;

        let Some(tile) = contraption.tiles.get(row).and_then(|row| row.get(col)) else {
            bail!("Cannot retrieve tile at pos: {:?}", beam.pos);
        };

        match (tile, beam.direction) {
            (Tile::EmptySpace | Tile::SplitterVertical, Direction::Up)
            | (Tile::MirrorSlash, Direction::Right)
            | (Tile::MirrorBackslash, Direction::Left) => {
                if row > 0 {
                    energised_tiles_helper(
                        Beam {
                            pos: (row - 1, col),
                            direction: Direction::Up,
                        },
                        contraption,
                        cache,
                    )
                } else {
                    Ok(())
                }
            }
            (Tile::EmptySpace | Tile::SplitterHorizontal, Direction::Right)
            | (Tile::MirrorSlash, Direction::Up)
            | (Tile::MirrorBackslash, Direction::Down) => {
                if col + 1 < contraption.size {
                    energised_tiles_helper(
                        Beam {
                            pos: (row, col + 1),
                            direction: Direction::Right,
                        },
                        contraption,
                        cache,
                    )
                } else {
                    Ok(())
                }
            }
            (Tile::EmptySpace | Tile::SplitterVertical, Direction::Down)
            | (Tile::MirrorSlash, Direction::Left)
            | (Tile::MirrorBackslash, Direction::Right) => {
                if row + 1 < contraption.size {
                    energised_tiles_helper(
                        Beam {
                            pos: (row + 1, col),
                            direction: Direction::Down,
                        },
                        contraption,
                        cache,
                    )
                } else {
                    Ok(())
                }
            }
            (Tile::EmptySpace | Tile::SplitterHorizontal, Direction::Left)
            | (Tile::MirrorSlash, Direction::Down)
            | (Tile::MirrorBackslash, Direction::Up) => {
                if col > 0 {
                    energised_tiles_helper(
                        Beam {
                            pos: (row, col - 1),
                            direction: Direction::Left,
                        },
                        contraption,
                        cache,
                    )
                } else {
                    Ok(())
                }
            }
            (Tile::SplitterVertical, Direction::Right)
            | (Tile::SplitterVertical, Direction::Left) => {
                if row > 0 {
                    energised_tiles_helper(
                        Beam {
                            pos: (row - 1, col),
                            direction: Direction::Up,
                        },
                        contraption,
                        cache,
                    )?;
                }

                if row + 1 < contraption.size {
                    energised_tiles_helper(
                        Beam {
                            pos: (row + 1, col),
                            direction: Direction::Down,
                        },
                        contraption,
                        cache,
                    )?;
                }

                Ok(())
            }
            (Tile::SplitterHorizontal, Direction::Up)
            | (Tile::SplitterHorizontal, Direction::Down) => {
                if col > 0 {
                    energised_tiles_helper(
                        Beam {
                            pos: (row, col - 1),
                            direction: Direction::Left,
                        },
                        contraption,
                        cache,
                    )?;
                }

                if col + 1 < contraption.size {
                    energised_tiles_helper(
                        Beam {
                            pos: (row, col + 1),
                            direction: Direction::Right,
                        },
                        contraption,
                        cache,
                    )?;
                }

                Ok(())
            }
        }
    }

    /// Lists all the possible start [Beam]s.
    fn start_beams(size: usize) -> impl Iterator<Item = Beam> {
        (0..size)
            .flat_map(move |row| {
                [
                    Beam {
                        pos: (row, 0),
                        direction: Direction::Right,
                    },
                    Beam {
                        pos: (row, size - 1), // safe because of the initial range
                        direction: Direction::Left,
                    },
                ]
            })
            .chain((0..size).flat_map(move |col| {
                [
                    Beam {
                        pos: (0, col),
                        direction: Direction::Down,
                    },
                    Beam {
                        pos: (size - 1, col), // safe because of the initial range
                        direction: Direction::Up,
                    },
                ]
            }))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r".|...\....
|.-.\.....
.....|-...
........|.
..........
.........\
..../.\\..
.-.-/..|..
.|....-|.\
..//.|....";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 46);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 51);
        }
    }
}
