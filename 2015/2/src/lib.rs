use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{cmp::min, str::FromStr};

    use anyhow::{Result, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let presents = parse_input_into_presents(input)?;

        Ok(presents.iter().map(Dim::wrapping_paper).sum())
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let presents = parse_input_into_presents(input)?;

        Ok(presents.iter().map(Dim::ribbon).sum())
    }

    struct Dim {
        l: u32,
        w: u32,
        h: u32,
    }

    impl FromStr for Dim {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let dim = s
                .split_terminator('x')
                .map(str::parse::<u32>)
                .collect::<Result<Vec<_>, _>>()?;

            if dim.len() != 3 {
                bail!("Invalid input: {}", s);
            }
            if dim.contains(&0) {
                bail!("Invalid zero dimension: {}", s);
            }

            Ok(Self {
                l: dim[0],
                w: dim[1],
                h: dim[2],
            })
        }
    }

    impl Dim {
        fn surface_area(&self) -> u32 {
            2 * (self.l * self.w + self.w * self.h + self.h * self.l)
        }

        fn vol(&self) -> u32 {
            self.l * self.w * self.h
        }

        fn wrapping_paper(&self) -> u32 {
            let smallest_surface = min(self.l * self.w, min(self.w * self.h, self.h * self.l));

            smallest_surface + self.surface_area()
        }

        fn ribbon(&self) -> u32 {
            let smallest_girth = 2 * min(self.l + self.w, min(self.w + self.h, self.h + self.l));

            smallest_girth + self.vol()
        }
    }

    fn parse_input_into_presents(input: &str) -> Result<Vec<Dim>> {
        input.lines().map(str::parse).collect()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("2x3x4").unwrap(), 58);
            assert_eq!(part_1("1x1x10").unwrap(), 43);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2("2x3x4").unwrap(), 34);
            assert_eq!(part_2("1x1x10").unwrap(), 14);
        }
    }
}
