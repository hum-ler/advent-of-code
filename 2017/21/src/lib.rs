use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{collections::HashMap, str::FromStr};

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        // See https://en.wikipedia.org/wiki/Dihedral_group_of_order_8.
        //
        // If we have 3 functions:
        //   (i) a: rotate 90 degrees;
        //  (ii) b: flip horizontally;
        // (iii) I: identity,
        // we can create all 8 permutations of the image by:
        //    (i)    I(e) => e
        //   (ii)    a(e) => a
        //  (iii)    a(r) => a^2
        //   (iv)  a(a^2) => a^3
        //    (v)  b(a^3) => a^3b
        //   (vi) a(a^3b) => a^2b
        //  (vii)  a(a^b) => ab
        // (viii)   a(ab) => b
        //
        // Note that for 2x2 on/off pixels, there are only 4 permutations:
        //   (i)   I(e) => e
        //  (ii)   a(e) => a
        // (iii)   a(a) => a^2
        //  (iv) a(a^2) => a^3

        iterate_enhance(5, input)
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        iterate_enhance(18, input)
    }

    #[derive(Clone, Copy, Eq, Hash, PartialEq)]
    enum Square {
        Square2([[bool; 2]; 2]),
        Square3([[bool; 3]; 3]),
        Square4([[bool; 4]; 4]),
    }

    impl FromStr for Square {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            if !s.is_ascii() {
                return Err(anyhow!("Invalid input (not ASCII): {}", s));
            }

            let pixels = s
                .split_terminator('/')
                .map(|token| {
                    token
                        .chars()
                        .map(|ch| match ch {
                            '#' => Ok(true),
                            '.' => Ok(false),
                            _ => Err(anyhow!("Invalid pixel: {}", ch)),
                        })
                        .collect::<Result<Vec<_>>>()
                })
                .collect::<Result<Vec<_>>>()?;

            if pixels.len() == 2 && pixels.iter().all(|vec| vec.len() == 2) {
                return Ok(Self::Square2([
                    [pixels[0][0], pixels[0][1]],
                    [pixels[1][0], pixels[1][1]],
                ]));
            }

            if pixels.len() == 3 && pixels.iter().all(|vec| vec.len() == 3) {
                return Ok(Self::Square3([
                    [pixels[0][0], pixels[0][1], pixels[0][2]],
                    [pixels[1][0], pixels[1][1], pixels[1][2]],
                    [pixels[2][0], pixels[2][1], pixels[2][2]],
                ]));
            }

            if pixels.len() == 4 && pixels.iter().all(|vec| vec.len() == 4) {
                return Ok(Self::Square4([
                    [pixels[0][0], pixels[0][1], pixels[0][2], pixels[0][3]],
                    [pixels[1][0], pixels[1][1], pixels[1][2], pixels[1][3]],
                    [pixels[2][0], pixels[2][1], pixels[2][2], pixels[2][3]],
                    [pixels[3][0], pixels[3][1], pixels[3][2], pixels[3][3]],
                ]));
            }

            Err(anyhow!("Invalid input: {}", s))
        }
    }

    impl Square {
        fn identity(self) -> Self {
            self
        }

        /// Rotates a [Square] by 90 degrees.
        fn rotate(self) -> Self {
            match self {
                Self::Square2([[a, b], [c, d]]) => Self::Square2([[c, a], [d, b]]),
                Self::Square3([[a, b, c], [d, e, f], [g, h, i]]) => {
                    Self::Square3([[g, d, a], [h, e, b], [i, f, c]])
                }
                Self::Square4(_) => unimplemented!(),
            }
        }

        /// Reflects a [Square] about the vertical axis i.e. flips the square horizontally.
        fn reflect(self) -> Self {
            match self {
                Self::Square2([[a, b], [c, d]]) => Self::Square2([[b, a], [d, c]]),
                Self::Square3([[a, b, c], [d, e, f], [g, h, i]]) => {
                    Self::Square3([[c, b, a], [f, e, d], [i, h, g]])
                }
                Self::Square4(_) => unimplemented!(),
            }
        }

        /// Gets the size of the side of a [Square].
        fn size(&self) -> usize {
            match self {
                Self::Square2(_) => 2,
                Self::Square3(_) => 3,
                Self::Square4(_) => 4,
            }
        }

        /// Gets an iterator for all 4 / 8 permutations of [Square::Square2] / [Square::Square3].
        fn permutations(self) -> impl Iterator<Item = Self> {
            SquarePermutations::from(self)
        }
    }

    type SquareFunction = Box<dyn Fn(Square) -> Square>;

    struct SquarePermutations {
        /// The state of the [Square].
        square: Square,

        /// The stack of [SquareFunction]s to apply to [SquarePermutations::square] to generate the
        /// next permutation.
        ///
        /// Note that this is a stack, the function at the end is applied first.
        functions_stack: Vec<SquareFunction>,
    }

    impl From<Square> for SquarePermutations {
        fn from(value: Square) -> Self {
            let functions_stack: Vec<SquareFunction> = match value {
                Square::Square2(_) => vec![
                    Box::new(Square::rotate),
                    Box::new(Square::rotate),
                    Box::new(Square::rotate),
                    Box::new(Square::identity),
                ],
                Square::Square3(_) => vec![
                    Box::new(Square::rotate),
                    Box::new(Square::rotate),
                    Box::new(Square::rotate),
                    Box::new(Square::reflect),
                    Box::new(Square::rotate),
                    Box::new(Square::rotate),
                    Box::new(Square::rotate),
                    Box::new(Square::identity),
                ],
                Square::Square4(_) => unimplemented!(),
            };

            Self {
                square: value,
                functions_stack,
            }
        }
    }

    impl Iterator for SquarePermutations {
        type Item = Square;

        fn next(&mut self) -> Option<Self::Item> {
            self.functions_stack.pop().map(|function| {
                self.square = function(self.square);

                self.square
            })
        }
    }

    /// An arbitrary-sized [Grid] made up by combining smaller [Square]s.
    struct Grid {
        pixels: Vec<Vec<bool>>,
    }

    impl Grid {
        /// Joins the given [Square] elements into a [Grid].
        fn join(iter: impl IntoIterator<Item = Square>) -> Result<Self> {
            let squares = iter.into_iter().collect::<Vec<_>>();

            let grid_size = squares.len().isqrt();
            if grid_size == 0 || grid_size * grid_size != squares.len() {
                return Err(anyhow!("Cannot find grid size"));
            }

            let mut pixels = Vec::new();
            for (row, chunk) in squares.chunks(grid_size).enumerate() {
                for _ in 0..squares[0].size() {
                    pixels.push(Vec::new());
                }

                for square in chunk {
                    match square {
                        Square::Square2(vec) => {
                            pixels[row * 2].extend(vec[0]);
                            pixels[row * 2 + 1].extend(vec[1]);
                        }
                        Square::Square3(vec) => {
                            pixels[row * 3].extend(vec[0]);
                            pixels[row * 3 + 1].extend(vec[1]);
                            pixels[row * 3 + 2].extend(vec[2]);
                        }
                        Square::Square4(vec) => {
                            pixels[row * 4].extend(vec[0]);
                            pixels[row * 4 + 1].extend(vec[1]);
                            pixels[row * 4 + 2].extend(vec[2]);
                            pixels[row * 4 + 3].extend(vec[3]);
                        }
                    }
                }
            }

            Ok(Self { pixels })
        }

        /// Splits the [Grid] into separate [Square]s. The size of the each square depends on
        /// whether the grid size is divisible by 2 or 3.
        fn split(self) -> impl Iterator<Item = Square> {
            let len = self.pixels.first().map_or(0, Vec::len);

            if len.is_multiple_of(2) {
                let mut squares = vec![vec![Square::Square2(Default::default()); len / 2]; len / 2];

                squares.iter_mut().enumerate().for_each(|(row, squares)| {
                    squares.iter_mut().enumerate().for_each(|(col, square)| {
                        if let Square::Square2(array) = square {
                            *array = [
                                [
                                    self.pixels[row * 2][col * 2],
                                    self.pixels[row * 2][col * 2 + 1],
                                ],
                                [
                                    self.pixels[row * 2 + 1][col * 2],
                                    self.pixels[row * 2 + 1][col * 2 + 1],
                                ],
                            ]
                        }
                    })
                });

                squares.into_iter().flatten()
            } else if len.is_multiple_of(3) {
                let mut squares = vec![vec![Square::Square3(Default::default()); len / 3]; len / 3];

                squares.iter_mut().enumerate().for_each(|(row, squares)| {
                    squares.iter_mut().enumerate().for_each(|(col, square)| {
                        if let Square::Square3(array) = square {
                            *array = [
                                [
                                    self.pixels[row * 3][col * 3],
                                    self.pixels[row * 3][col * 3 + 1],
                                    self.pixels[row * 3][col * 3 + 2],
                                ],
                                [
                                    self.pixels[row * 3 + 1][col * 3],
                                    self.pixels[row * 3 + 1][col * 3 + 1],
                                    self.pixels[row * 3 + 1][col * 3 + 2],
                                ],
                                [
                                    self.pixels[row * 3 + 2][col * 3],
                                    self.pixels[row * 3 + 2][col * 3 + 1],
                                    self.pixels[row * 3 + 2][col * 3 + 2],
                                ],
                            ]
                        }
                    })
                });

                squares.into_iter().flatten()
            } else {
                unreachable!()
            }
        }

        /// Enhances the image represented by the [Grid], by splitting itself into [Square]s,
        /// applying the given rules, and re-combining the image.
        fn enhance(self, rules: &HashMap<Square, Square>) -> Result<Self> {
            Grid::join(self.split().filter_map(|square| {
                square.permutations().find_map(|permutation| {
                    if rules.contains_key(&permutation) {
                        Some(rules[&permutation])
                    } else {
                        None
                    }
                })
            }))
        }
    }

    fn iterate_enhance(cycles: usize, rules: &str) -> Result<usize> {
        let rules = parse_input_into_rules(rules)?;

        let mut grid = Grid::join([Square::Square3([
            [false, true, false],
            [false, false, true],
            [true, true, true],
        ])])?;

        for _ in 0..cycles {
            grid = grid.enhance(&rules)?;
        }

        Ok(grid
            .pixels
            .into_iter()
            .flatten()
            .filter(|pixel| *pixel)
            .count())
    }

    fn parse_input_into_rules(input: &str) -> Result<HashMap<Square, Square>> {
        input
            .lines()
            .map(|line| {
                let Some((search, replace)) = line.split_once(" => ") else {
                    return Err(anyhow!(
                        "Cannot split input into search and replace: {}",
                        line
                    ));
                };

                let search = search.parse()?;
                let replace = replace.parse()?;

                Ok((search, replace))
            })
            .collect()
    }

    #[cfg(test)]
    mod tests {
        use std::collections::HashSet;

        use super::*;

        #[test]
        fn example_1() {
            let input = r"../.# => ##./#../...
.#./..#/### => #..#/..../..../#..#";

            assert_eq!(iterate_enhance(2, input).unwrap(), 12);
        }

        #[test]
        fn test_1() {
            let square = ".#/..".parse::<Square>().unwrap();
            assert_eq!(square.permutations().collect::<HashSet<_>>().len(), 4);

            let square = "##./.#./..#".parse::<Square>().unwrap();
            assert_eq!(square.permutations().collect::<HashSet<_>>().len(), 8);
        }
    }
}
