use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::range::RangeInclusive;

    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<u16> {
        // There are 3 possible outcomes for pixels outside the immediate area of interest,
        // depending on the algorithm values for 0 and 511:
        //   - pixel remains off (off, ?)
        //   - pixel turns on and stays on (on, on)
        //   - pixel alternates between on and off (on, off)
        // Given how the question is phrased (the number of light pixels after an even number of
        // applications), we should be dealing with only 2 cases:
        //   - on, off
        //   - off, ?

        let (algo, mut image) = parse_input_into_algo_and_image(input)?;

        for turn in 0..2 {
            apply_algo(&mut image, &algo, get_default(turn, &algo));
        }

        Ok(image
            .pixels
            .into_iter()
            .take(image.area_of_interest.last + 1)
            .skip(image.area_of_interest.start)
            .map(|row| {
                row.into_iter()
                    .take(image.area_of_interest.last + 1)
                    .skip(image.area_of_interest.start)
                    .sum::<u16>()
            })
            .sum())
    }

    pub(super) fn part_2(input: &str) -> Result<u16> {
        let (algo, mut image) = parse_input_into_algo_and_image(input)?;

        for turn in 0..50 {
            apply_algo(&mut image, &algo, get_default(turn, &algo));
        }

        Ok(image
            .pixels
            .into_iter()
            .take(image.area_of_interest.last + 1)
            .skip(image.area_of_interest.start)
            .map(|row| {
                row.into_iter()
                    .take(image.area_of_interest.last + 1)
                    .skip(image.area_of_interest.start)
                    .sum::<u16>()
            })
            .sum())
    }

    type Pos = (usize, usize);

    type Algo = [u16; 512];

    fn parse_input_into_algo_and_image(input: &str) -> Result<(Algo, Image)> {
        let Some((algo, image)) = input.split_once("\n\n") else {
            bail!("Cannot split input into algo and image: {}", input);
        };

        let algo = algo
            .chars()
            .map(|ch| match ch {
                '.' => Ok(0),
                '#' => Ok(1),
                _ => Err(anyhow!("Invalid value: {}", ch)),
            })
            .collect::<Result<Vec<_>>>()?
            .try_into()
            .map_err(|v: Vec<_>| anyhow!("Cannot convert vec to algo: len = {}", v.len()))?;

        let image = image.parse()?;

        Ok((algo, image))
    }

    #[derive(Clone)]
    struct Image {
        pixels: Vec<Vec<u16>>,
        area_of_interest: RangeInclusive<usize>,
    }

    impl std::str::FromStr for Image {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let lines = s.lines().collect::<Vec<_>>();
            if lines.is_empty() || lines.len() > Self::MAX_INPUT_SIZE {
                bail!("Invalid row count: {}", lines.len());
            }

            let area_of_interest_start = Self::AREA_OF_INTEREST_START;
            let area_of_interest_last = area_of_interest_start + lines.len();
            let area_of_interest = (area_of_interest_start..=area_of_interest_last).into();

            if lines.first().map_or(0, |line| line.chars().count()) != lines.len() {
                bail!("Image is not a square");
            }

            let mut pixels = vec![vec![0; Self::MAX_IMAGE_SIZE]; Self::MAX_IMAGE_SIZE];

            for (row, line) in lines.into_iter().enumerate() {
                for (col, ch) in line.char_indices() {
                    pixels[area_of_interest_start + row][area_of_interest_start + col] = match ch {
                        '.' => 0,
                        '#' => 1,
                        _ => bail!("Invalid pixel: {}", ch),
                    }
                }
            }

            Ok(Self {
                pixels,
                area_of_interest,
            })
        }
    }

    impl Image {
        /// Maximum size of the starting image that we can support.
        ///
        /// Note that example size is 5, input size is 100.
        const MAX_INPUT_SIZE: usize = 100;

        /// Maximum number of applications of the algorithm that we can support. This affects how
        /// big of a border we need around the starting image.
        const MAX_APPLICATIONS: usize = 50;

        /// Ultimate size of the [Image::pixels].
        const MAX_IMAGE_SIZE: usize = Self::MAX_INPUT_SIZE + Self::MAX_APPLICATIONS * 2 * 2 + 2;

        /// The offset where we pin the starting image.
        const AREA_OF_INTEREST_START: usize = Self::MAX_APPLICATIONS * 2 + 1;

        /// Expands [Image::area_of_interest] by `border`, initialising the new pixels as `default`.
        fn expand_area_of_interest(&mut self, border: usize, default: u16) {
            for _ in 0..border {
                if self.area_of_interest.start > 0 {
                    self.area_of_interest.start -= 1;
                    self.area_of_interest.last += 1;

                    self.pixels[self.area_of_interest.start]
                        .iter_mut()
                        .take(self.area_of_interest.last)
                        .skip(self.area_of_interest.start + 1)
                        .for_each(|pixel| *pixel = default);
                    self.pixels[self.area_of_interest.last]
                        .iter_mut()
                        .take(self.area_of_interest.last)
                        .skip(self.area_of_interest.start + 1)
                        .for_each(|pixel| *pixel = default);

                    for row in self.area_of_interest {
                        self.pixels[row][self.area_of_interest.start] = default;
                        self.pixels[row][self.area_of_interest.last] = default;
                    }
                }
            }
        }
    }

    /// Gets the default pixel outside of [Image::area_of_interest].
    fn get_default(turn: usize, algo: &Algo) -> u16 {
        match (algo[0], algo[511]) {
            (0, _) => 0, // always dark
            (1, 0) => {
                // Alternates between light and dark.
                if turn & 1 == 1 { 1 } else { 0 }
            }
            _ => unreachable!(),
        }
    }

    /// Applies the [Algo] on the given [Image] one time.
    fn apply_algo(image: &mut Image, algo: &Algo, default: u16) {
        image.expand_area_of_interest(2, default);

        let snapshot = image.clone();

        for row in image.area_of_interest {
            for col in image.area_of_interest {
                image.pixels[row][col] = algo[get_algo_index((row, col), &snapshot, default)];
            }
        }
    }

    /// Gets the index into [Algo] for the given [Pos], based on a square of 3x3 pixels around the
    /// position.
    fn get_algo_index(pos: Pos, image: &Image, default: u16) -> usize {
        let (row, col) = pos;

        ((get_bit((row - 1, col - 1), image, default) << 8)
            | (get_bit((row - 1, col), image, default) << 7)
            | (get_bit((row - 1, col + 1), image, default) << 6)
            | (get_bit((row, col - 1), image, default) << 5)
            | (get_bit((row, col), image, default) << 4)
            | (get_bit((row, col + 1), image, default) << 3)
            | (get_bit((row + 1, col - 1), image, default) << 2)
            | (get_bit((row + 1, col), image, default) << 1)
            | get_bit((row + 1, col + 1), image, default)) as usize
    }

    /// Gets the pixel value at the given [Pos].
    ///
    /// Returns `default` if the position falls outside [Image::area_of_interest].
    fn get_bit(pos: Pos, image: &Image, default: u16) -> u16 {
        let (row, col) = pos;

        if image.area_of_interest.contains(&row) && image.area_of_interest.contains(&col) {
            image.pixels[row][col]
        } else {
            default
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "..#.#..#####.#.#.#.###.##.....###.##.#..###.####..#####..#....#..#..##..###..######.###...####..#..#####..##..#.#####...##.#.#..#.##..#.#......#.###.######.###.####...#.##.##..#..#..#####.....#.#....###..#.##......#.....#..#..#..##..#...##.######.####.####.#.#...#.......#..#.#.#...####.##.#......#..#...##.#.##..#...##.#.##..###.#......#.#.......#.#.#.####.###.##...#.....####.#..#..#.##.#....##..#.####....##...##..#...#......#.#.......#.......##..####..#...#.#.#...##..#.#..###..#####........#..####......#..#

#..#.
#....
##..#
..#..
..###";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 35);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 3351);
        }
    }
}
