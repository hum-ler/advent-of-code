use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Result, anyhow};
    use itertools::Itertools;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let triangles = input
            .lines()
            .map(parse_triangle)
            .collect::<Result<Vec<_>>>()?;

        Ok(triangles.into_iter().filter(is_possible).count())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let triangles = input
            .lines()
            .collect::<Vec<_>>()
            .chunks(3)
            .map(parse_chunk)
            .flatten_ok()
            .collect::<Result<Vec<_>>>()?;

        Ok(triangles.into_iter().filter(is_possible).count())
    }

    /// (side_1, side_2, side_3)
    type Triangle = (u32, u32, u32);

    fn parse_triangle(s: &str) -> Result<Triangle> {
        let sides = s
            .split_whitespace()
            .map(str::parse)
            .collect::<Result<Vec<_>, _>>()?;
        if sides.len() != 3 {
            return Err(anyhow!("Invalid input: {}", s));
        }

        Ok((sides[0], sides[1], sides[2]))
    }

    fn is_possible(triangle: &Triangle) -> bool {
        triangle.0 + triangle.1 > triangle.2
            && triangle.1 + triangle.2 > triangle.0
            && triangle.2 + triangle.0 > triangle.1
    }

    /// Parses a chunk of 3 lines into 3 [Triangle]s.
    ///
    /// A chunk of &["1 2 3", "4 5 6", "7 8 9"] will always yield triangles [(1, 4, 7), (2, 5, 8),
    /// (3, 6, 9)] in this order.
    ///
    /// Return Err if chunk size is not exactly 3.
    fn parse_chunk(chunk: &[&str]) -> Result<[Triangle; 3]> {
        let temp_triangles = chunk
            .iter()
            .map(|line| parse_triangle(line))
            .collect::<Result<Vec<_>>>()?;
        if temp_triangles.len() != 3 {
            return Err(anyhow!("Invalid chunk: {:?}", chunk));
        }

        Ok([
            (
                temp_triangles[0].0,
                temp_triangles[1].0,
                temp_triangles[2].0,
            ),
            (
                temp_triangles[0].1,
                temp_triangles[1].1,
                temp_triangles[2].1,
            ),
            (
                temp_triangles[0].2,
                temp_triangles[1].2,
                temp_triangles[2].2,
            ),
        ])
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("5 10 25").unwrap(), 0);
        }

        #[test]
        fn test_2() {
            let input = [
                "101 301 501",
                "102 302 502",
                "103 303 503",
                "201 401 601",
                "202 402 602",
                "203 403 603",
            ];

            assert!(parse_chunk(&input[..2]).is_err());
            assert!(parse_chunk(&input).is_err());

            assert_eq!(
                parse_chunk(&input[..3]).unwrap(),
                [(101, 102, 103), (301, 302, 303), (501, 502, 503)]
            );
            assert_eq!(
                parse_chunk(&input[3..]).unwrap(),
                [(201, 202, 203), (401, 402, 403), (601, 602, 603)]
            );
        }
    }
}
