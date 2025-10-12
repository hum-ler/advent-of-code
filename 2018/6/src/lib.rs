use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::cmp::{max, min};

    use anyhow::{Result, anyhow};
    use itertools::Itertools;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let coords = parse_input_into_coords(input)?;

        let (top_left, bottom_right) = bounding_box(&coords);

        // Find the areas (within the bounding box) for each coord. If the coord's area touches the
        // boundary of this box, it will go on to infinity.
        let mut areas = vec![0; coords.len()];
        for x in top_left.0..=bottom_right.0 {
            for y in top_left.1..=bottom_right.1 {
                let nearest_coords = coords
                    .iter()
                    .enumerate()
                    .min_set_by_key(|(_, coord)| manhatten_distance(coord, &(x, y)));

                // Ignore ties.
                if nearest_coords.len() == 1
                    && let Some((index, _)) = nearest_coords.first()
                {
                    if x == top_left.0
                        || x == bottom_right.0
                        || y == top_left.1
                        || y == bottom_right.1
                    {
                        // Coord's area touches the boundary, reset to 0.
                        areas[*index] = 0;
                    } else {
                        areas[*index] += 1;
                    }
                }
            }
        }

        areas
            .into_iter()
            .max()
            .ok_or(anyhow!("Cannot find max area"))
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        region_size(input, 10000)
    }

    fn parse_input_into_coords(input: &str) -> Result<Vec<Pos>> {
        input
            .lines()
            .map(|line| {
                let Some((x, y)) = line.split_once(", ") else {
                    return Err(anyhow!("Cannot split input into x and y: {}", line));
                };

                Ok((x.parse()?, y.parse()?))
            })
            .collect()
    }

    /// (x, y)
    type Pos = (usize, usize);

    fn bounding_box(coords: &[Pos]) -> (Pos, Pos) {
        coords.iter().fold(
            ((usize::MAX, usize::MAX), (usize::MIN, usize::MIN)),
            |acc, pos| {
                (
                    (min(acc.0.0, pos.0), min(acc.0.1, pos.1)),
                    (max(acc.1.0, pos.0), max(acc.1.1, pos.1)),
                )
            },
        )
    }

    fn manhatten_distance(pos: &Pos, other: &Pos) -> usize {
        pos.0.abs_diff(other.0) + pos.1.abs_diff(other.1)
    }

    /// Finds the size of the region within which the sum of distances to every coord < cap.
    fn region_size(input: &str, cap: usize) -> Result<usize> {
        let coords = parse_input_into_coords(input)?;

        let (top_left, bottom_right) = bounding_box(&coords);

        Ok((top_left.0..=bottom_right.0)
            .map(|x| {
                (top_left.1..=bottom_right.1)
                    .filter(|y| {
                        coords
                            .iter()
                            .map(|coord| manhatten_distance(coord, &(x, *y)))
                            .sum::<usize>()
                            < cap
                    })
                    .count()
            })
            .sum())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"1, 1
1, 6
8, 3
3, 4
5, 5
8, 9";

            assert_eq!(part_1(input).unwrap(), 17);
        }

        #[test]
        fn example_2() {
            let input = r"1, 1
1, 6
8, 3
3, 4
5, 5
8, 9";

            assert_eq!(region_size(input, 32).unwrap(), 16);
        }
    }
}
