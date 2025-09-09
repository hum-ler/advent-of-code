use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{collections::VecDeque, fmt::Display, str::FromStr};

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        // We have to go through all the instructions (at least until the last Instruction::Rect)
        // because the Rect can overlap existing pixels that are "on".

        let instructions = input.lines().map(str::parse).collect::<Result<Vec<_>>>()?;

        let screen = run(&instructions, 50, 6)?;

        Ok(screen.count_on_pixels())
    }

    pub(super) fn part_2(input: &str) -> Result<String> {
        let instructions = input.lines().map(str::parse).collect::<Result<Vec<_>>>()?;

        Ok(run(&instructions, 50, 6)?.to_string())
    }

    enum Instruction {
        Rect(usize, usize),
        RotateRow(usize, usize),
        RotateCol(usize, usize),
    }

    impl FromStr for Instruction {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            if s.starts_with("rect ") {
                let Some((width, height)) = s.strip_prefix("rect ").and_then(|s| s.split_once('x'))
                else {
                    return Err(anyhow!("Cannot split input into width and height: {}", s));
                };

                let width = width.parse()?;
                let height = height.parse()?;

                Ok(Instruction::Rect(width, height))
            } else if s.starts_with("rotate row y=") {
                let Some((row, size)) = s
                    .strip_prefix("rotate row y=")
                    .and_then(|s| s.split_once(" by "))
                else {
                    return Err(anyhow!("Cannot split input into row and size: {}", s));
                };

                let row = row.parse()?;
                let size = size.parse()?;

                Ok(Instruction::RotateRow(row, size))
            } else if s.starts_with("rotate column x=") {
                let Some((col, size)) = s
                    .strip_prefix("rotate column x=")
                    .and_then(|s| s.split_once(" by "))
                else {
                    return Err(anyhow!("Cannot split input into col and size: {}", s));
                };

                let col = col.parse()?;
                let size = size.parse()?;

                Ok(Instruction::RotateCol(col, size))
            } else {
                Err(anyhow!("Invalid instruction: {}", s))
            }
        }
    }

    impl Instruction {
        fn exec(&self, screen: &mut Screen) -> Result<()> {
            match self {
                Instruction::Rect(width, height) => {
                    if *width > screen.width {
                        return Err(anyhow!("Invalid width: {}", width));
                    }
                    if *height > screen.height {
                        return Err(anyhow!("Invalid height: {}", height));
                    }

                    for row in 0..*height {
                        for col in 0..*width {
                            screen.pixels[row][col] = true;
                        }
                    }
                }
                Instruction::RotateRow(row, size) => {
                    if *row >= screen.height {
                        return Err(anyhow!("Invalid row: {}", row));
                    }

                    screen.pixels[*row].rotate_right(*size);
                }
                Instruction::RotateCol(col, size) => {
                    if *col >= screen.width {
                        return Err(anyhow!("Invalid col: {}", col));
                    }

                    let mut snapshot = (0..screen.height)
                        .map(|row| screen.pixels[row][*col])
                        .collect::<VecDeque<_>>();
                    snapshot.rotate_right(*size);

                    for (row, pixel) in snapshot.into_iter().enumerate() {
                        screen.pixels[row][*col] = pixel;
                    }
                }
            }

            Ok(())
        }
    }

    struct Screen {
        /// The display pixels as [row][col].
        ///
        /// We prioritise left-right shifting over top-down shifting, based on the assumption that
        /// screen height is small compared to width.
        pixels: Vec<VecDeque<bool>>,

        width: usize,
        height: usize,
    }

    impl Display for Screen {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            for (row, pixels) in self.pixels.iter().enumerate() {
                for pixel in pixels {
                    if *pixel {
                        write!(f, "#")?;
                    } else {
                        write!(f, " ")?;
                    }
                }

                if row != self.height - 1 {
                    writeln!(f)?;
                }
            }

            Ok(())
        }
    }

    impl Screen {
        fn new(width: usize, height: usize) -> Self {
            Self {
                pixels: vec![VecDeque::from(vec![false; width]); height],
                width,
                height,
            }
        }

        fn count_on_pixels(&self) -> usize {
            self.pixels.iter().flatten().filter(|&pixel| *pixel).count()
        }
    }

    /// Runs [Instruction]s on a display of the given size, and returns the resultant [Screen].
    fn run(instructions: &[Instruction], width: usize, height: usize) -> Result<Screen> {
        let mut screen = Screen::new(width, height);

        instructions
            .iter()
            .try_for_each(|instruction| instruction.exec(&mut screen))?;

        Ok(screen)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let instructions = [
                Instruction::Rect(3, 2),
                Instruction::RotateCol(1, 1),
                Instruction::RotateRow(0, 4),
                Instruction::RotateCol(1, 1),
            ];

            let screen = run(&instructions, 7, 3).unwrap();

            assert_eq!(screen.count_on_pixels(), 6);
        }

        #[test]
        fn test_1() {
            let instructions = [
                Instruction::Rect(3, 2),
                Instruction::RotateCol(1, 1),
                Instruction::RotateRow(0, 4),
                Instruction::RotateCol(1, 1),
            ];

            let screen = run(&instructions, 7, 3).unwrap();

            assert_eq!(
                screen.pixels,
                [
                    [false, true, false, false, true, false, true],
                    [true, false, true, false, false, false, false],
                    [false, true, false, false, false, false, false]
                ]
            );
        }
    }
}
