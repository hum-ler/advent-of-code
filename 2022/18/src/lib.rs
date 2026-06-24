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
        range::RangeInclusive,
        str::FromStr,
    };

    use anyhow::{Result, bail};
    use pathfinding::directed::bfs::bfs_reach;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        // The range in each dimension is fairly small (0..=19). We use i8 to represent the
        // coordinates so that we can dip into the negative.

        let cubes = input
            .lines()
            .map(str::parse::<Cube>)
            .collect::<Result<Vec<_>>>()?;

        Ok(cubes
            .iter()
            .map(|cube| {
                cube.neighbours()
                    .into_iter()
                    .filter(|cube| !cubes.contains(cube))
                    .count()
            })
            .sum())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let cubes = input
            .lines()
            .map(str::parse::<Cube>)
            .collect::<Result<Vec<_>>>()?;

        let opened_positions = find_opened_positions(&cubes);

        Ok(cubes
            .iter()
            .map(|cube| {
                cube.neighbours()
                    .into_iter()
                    .filter(|cube| opened_positions.contains(cube))
                    .count()
            })
            .sum())
    }

    /// (x, y, z)
    #[derive(Clone, Copy, Eq, Hash, PartialEq)]
    struct Cube(i8, i8, i8);

    impl FromStr for Cube {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let coords = s
                .split_terminator(',')
                .map(str::parse)
                .collect::<Result<Vec<_>, _>>()?;
            if coords.len() != 3 {
                bail!("Invalid num of dimensions (expected 3): {}", coords.len());
            }

            Ok(Self(coords[0], coords[1], coords[2]))
        }
    }

    impl Cube {
        fn neighbours(&self) -> [Cube; 6] {
            let &Self(x, y, z) = self;

            [
                Cube(x - 1, y, z),
                Cube(x + 1, y, z),
                Cube(x, y - 1, z),
                Cube(x, y + 1, z),
                Cube(x, y, z - 1),
                Cube(x, y, z + 1),
            ]
        }
    }

    /// (x_range, y_range, z_range)
    type BoundingBox<T> = (RangeInclusive<T>, RangeInclusive<T>, RangeInclusive<T>);

    /// Finds the bounding box (ranges in the x-, y- and z-directions) spanned by the given [Cube]s.
    fn find_bounding_box(cubes: &[Cube]) -> BoundingBox<i8> {
        let min_max_values = cubes.iter().fold(
            (i8::MAX, i8::MIN, i8::MAX, i8::MIN, i8::MAX, i8::MIN),
            |acc, &Cube(x, y, z)| {
                (
                    min(acc.0, x),
                    max(acc.1, x),
                    min(acc.2, y),
                    max(acc.3, y),
                    min(acc.4, z),
                    max(acc.5, z),
                )
            },
        );

        (
            (min_max_values.0..=min_max_values.1).into(),
            (min_max_values.2..=min_max_values.3).into(),
            (min_max_values.4..=min_max_values.5).into(),
        )
    }

    /// Expands the given bounding box (ranges in the x-, y- and z-directions) by 1.
    fn expand_bounding_box(bounding_box: BoundingBox<i8>) -> BoundingBox<i8> {
        (
            (bounding_box.0.start - 1..=bounding_box.0.last + 1).into(),
            (bounding_box.1.start - 1..=bounding_box.1.last + 1).into(),
            (bounding_box.2.start - 1..=bounding_box.2.last + 1).into(),
        )
    }

    /// Creates the set of opened positions surrounding the given [Cube]s that are not trapped as
    /// air bubbles.
    ///
    /// Returns all opened positions within an expanded bounding box around the Cubes. This is not
    /// the minimal set.
    fn find_opened_positions(cubes: &[Cube]) -> HashSet<Cube> {
        let bounding_box = expand_bounding_box(find_bounding_box(cubes));

        let start = Cube(
            bounding_box.0.start,
            bounding_box.1.start,
            bounding_box.2.start,
        );

        bfs_reach(start, |node| successors(node, cubes, bounding_box)).collect()
    }

    fn successors(node: &Cube, cubes: &[Cube], bounding_box: BoundingBox<i8>) -> Vec<Cube> {
        node.neighbours()
            .into_iter()
            .filter(|cube| {
                let Cube(x, y, z) = cube;

                !cubes.contains(cube)
                    && bounding_box.0.contains(x)
                    && bounding_box.1.contains(y)
                    && bounding_box.2.contains(z)
            })
            .collect()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"2,2,2
1,2,2
3,2,2
2,1,2
2,3,2
2,2,1
2,2,3
2,2,4
2,2,6
1,2,5
3,2,5
2,1,5
2,3,5";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 64);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 58);
        }
    }
}
