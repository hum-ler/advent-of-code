use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Context, Result, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let chars = input.chars().collect::<Vec<_>>();
        if !chars.len().is_multiple_of(IMAGE_LAYER_SIZE) {
            bail!("Input is wrong size (not multiple of {})", IMAGE_LAYER_SIZE);
        }

        let layer_with_least_zeroes = chars
            .chunks(IMAGE_LAYER_SIZE)
            .min_by_key(|chunk| chunk.iter().filter(|&digit| *digit == '0').count())
            .context("Cannot find layer with the least zeroes")?;

        let ones = layer_with_least_zeroes
            .iter()
            .filter(|&digit| *digit == '1')
            .count();
        let twos = layer_with_least_zeroes
            .iter()
            .filter(|&digit| *digit == '2')
            .count();

        Ok(ones * twos)
    }

    pub(super) fn part_2(input: &str) -> Result<String> {
        let chars = input.chars().collect::<Vec<_>>();
        if !chars.len().is_multiple_of(IMAGE_LAYER_SIZE) {
            bail!("Input is wrong size (not multiple of {})", IMAGE_LAYER_SIZE);
        }

        let layers = chars.chunks(IMAGE_LAYER_SIZE).collect::<Vec<_>>();
        let pixels = (0..IMAGE_LAYER_SIZE)
            .map(|index| layers.iter().map(move |layer| layer[index]))
            .map(flatten_pixel)
            .collect::<Vec<_>>();

        print_image(&pixels)
    }

    const IMAGE_ROWS: usize = 6;
    const IMAGE_COLS: usize = 25;
    const IMAGE_LAYER_SIZE: usize = IMAGE_ROWS * IMAGE_COLS;

    fn flatten_pixel(mut pixel_layers: impl Iterator<Item = char>) -> char {
        if let Some(colour) = pixel_layers.find(|ch| *ch == '0' || *ch == '1') {
            return colour;
        }

        '2'
    }

    fn print_image(image: &[char]) -> Result<String> {
        if image.len() != IMAGE_LAYER_SIZE {
            bail!(
                "Image is wrong size (not {}): {}",
                IMAGE_LAYER_SIZE,
                image.len()
            );
        }

        let mut output = String::new();
        for row in 0..IMAGE_ROWS {
            for col in 0..IMAGE_COLS {
                match image[row * IMAGE_COLS + col] {
                    '0' => output.push('.'),
                    '1' => output.push('#'),
                    '2' => output.push(' '),
                    ch => bail!("Invalid pixel: {}", ch),
                }
            }
            if row != IMAGE_ROWS - 1 {
                output.push('\n');
            }
        }

        Ok(output)
    }
}
