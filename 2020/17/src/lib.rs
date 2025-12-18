use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{
        cmp::{max, min},
        collections::HashSet,
    };

    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let mut pocket_dim = parse_input_into_pocket_dim::<3>(input)?;

        for _ in 0..6 {
            pocket_dim = cycle(pocket_dim);
        }

        Ok(pocket_dim.len())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let mut pocket_dim = parse_input_into_pocket_dim::<4>(input)?;

        for _ in 0..6 {
            pocket_dim = cycle(pocket_dim);
        }

        Ok(pocket_dim.len())
    }

    /// [x, y, z] or [x, y, z, w]
    type Pos<const N: usize> = [i32; N];

    /// {active_cubes}
    type PocketDim<const N: usize> = HashSet<Pos<N>>;

    /// (dim_min, dim_max)
    type DimRange = (i32, i32);

    /// [(dim_min, dim_max)]
    type BoundingBox<const N: usize> = [DimRange; N];

    fn parse_input_into_pocket_dim<const N: usize>(input: &str) -> Result<PocketDim<N>> {
        if N < 2 {
            bail!("Invalid dim (must be 2 or above): {}", N);
        }

        input
            .lines()
            .enumerate()
            .flat_map(|(y, line)| {
                line.char_indices().filter_map(move |(x, ch)| match ch {
                    '#' => {
                        let pos = std::array::from_fn(|dim| match dim {
                            0 => x as i32,
                            1 => y as i32,
                            _ => 0,
                        });

                        Some(Ok(pos))
                    }
                    '.' => None,
                    _ => Some(Err(anyhow!("Invalid cube: {}", ch))),
                })
            })
            .collect()
    }

    fn neighbours<const N: usize>(pos: &Pos<N>) -> impl Iterator<Item = Pos<N>> {
        let dim_ranges = std::array::from_fn(|dim| (pos[dim] - 1, pos[dim] + 1));

        cartesian_product(dim_ranges).filter(move |neighbour| neighbour != pos)
    }

    fn bounding_box<const N: usize>(pocket_dim: &PocketDim<N>) -> BoundingBox<N> {
        pocket_dim
            .iter()
            .fold([(i32::MAX, i32::MIN); N], |mut acc, pos| {
                for dim in 0..N {
                    acc[dim].0 = min(acc[dim].0, pos[dim]);
                    acc[dim].1 = max(acc[dim].1, pos[dim]);
                }

                acc
            })
    }

    fn count_active_neighbours<const N: usize>(pos: &Pos<N>, pocket_dim: &PocketDim<N>) -> usize {
        neighbours(pos)
            .filter(|neighbour| pocket_dim.contains(neighbour))
            .count()
    }

    /// Progresses [PocketDim] by 1 cycle.
    fn cycle<const N: usize>(pocket_dim: PocketDim<N>) -> PocketDim<N> {
        let bounding_box = bounding_box(&pocket_dim);

        let dim_ranges =
            std::array::from_fn(|dim| (bounding_box[dim].0 - 1, bounding_box[dim].1 + 1));

        cartesian_product(dim_ranges)
            .filter(|pos| {
                match (
                    pocket_dim.contains(pos),
                    count_active_neighbours(pos, &pocket_dim),
                ) {
                    (true, 2..=3) => true,
                    (true, _) => false,
                    (false, 3) => true,
                    (false, _) => false,
                }
            })
            .collect()
    }

    /// Iterates through all possible [Pos]s based on the [DimRange]s.
    fn cartesian_product<const N: usize>(
        dim_ranges: [DimRange; N],
    ) -> impl Iterator<Item = Pos<N>> {
        let invalid_dim_range = dim_ranges
            .iter()
            .any(|(dim_min, dim_max)| dim_min > dim_max);

        let mut counters = std::array::from_fn(|dim| dim_ranges[dim].0);
        let mut overflowed = false;

        std::iter::from_fn(move || {
            if invalid_dim_range || overflowed {
                return None;
            }

            let output = counters;

            let mut dim = N - 1;

            loop {
                // Increment counter for curr dim if possible ...
                if counters[dim] < dim_ranges[dim].1 {
                    counters[dim] += 1;

                    break;
                } else {
                    // ... else reset.
                    counters[dim] = dim_ranges[dim].0;
                }

                // Carry over to the next dim.
                if dim > 0 {
                    dim -= 1;
                } else {
                    // We are done.
                    overflowed = true;

                    break;
                }
            }

            Some(output)
        })
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r".#.
..#
###";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 112);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 848);
        }

        #[test]
        fn test_1() {
            assert_eq!(
                cartesian_product([(-4, -2), (2, 4)]).collect::<Vec<_>>(),
                [
                    [-4, 2],
                    [-4, 3],
                    [-4, 4],
                    [-3, 2],
                    [-3, 3],
                    [-3, 4],
                    [-2, 2],
                    [-2, 3],
                    [-2, 4],
                ]
            );

            assert_eq!(
                cartesian_product([(1, 1), (2, 2), (3, 3)]).collect::<Vec<_>>(),
                [[1, 2, 3]]
            );
            assert_eq!(
                cartesian_product([(1, 2), (1, 1), (1, 1)]).collect::<Vec<_>>(),
                [[1, 1, 1], [2, 1, 1]]
            );
            assert_eq!(
                cartesian_product([(1, 1), (1, 2), (1, 1)]).collect::<Vec<_>>(),
                [[1, 1, 1], [1, 2, 1]]
            );
            assert_eq!(
                cartesian_product([(1, 1), (1, 1), (1, 2)]).collect::<Vec<_>>(),
                [[1, 1, 1], [1, 1, 2]]
            );

            assert!(cartesian_product([(1, 0), (0, 1)]).next().is_none());
        }
    }
}
