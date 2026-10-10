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

    use anyhow::{Result, bail};
    use itertools::Itertools;
    use nalgebra::{Point3, Vector3, matrix, point, vector};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        // L_0: P_0 + t_0 * v_0
        // L_1: P_0 + t_1 * v_1
        //
        // At the intersection:
        //          P_0 + t_0 * v_0 = P_1 + t_1 * v_1
        // => v_0 * t_0 - v_1 * t_1 = P_1 - P_0
        //
        // Solve for t_0 and t_1, where t_0, t_1 >= 0;
        // and that:
        //   x = P_0.x + t_0 * v_0.x
        //   y = P_0.y + t_0 * v_0.y
        // where lower_bound <= x, y <= upper_bound.

        find_x_y_collisions(input, (200000000000000.0..=400000000000000.0).into())
    }

    pub(super) fn part_2(input: &str) -> Result<i64> {
        // L_0: P_0 + t_0 * v_0
        // L_1: P_1 + t_1 * v_1
        // L_2: P_2 + t_2 * v_2
        //
        // We want to solve for t_0, t_1, t_2, where t_0, t_1, t_2 >= 0;
        // such that, the 3 points on the 3 lines are collinear. From there we can find the
        // displacement vectors:
        // D_1: (P_1 + t_1 * v_1) - (P_0 + t_0 * v_0)
        // D_2: (P_2 + t_2 * v_2) - (P_0 + t_0 * v_0)
        // Since the points are collinear, the cross-product of D_1 and D_2 is the 0 vector:
        //             | x y z |
        // D_1 x D_2 = |       | = 0
        //             |       |

        dbg!(input);

        todo!()
    }

    struct Hailstone3 {
        point: Point3<f64>,
        direction: Vector3<f64>,
    }

    impl std::str::FromStr for Hailstone3 {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((point, direction)) = s.split_once(" @ ") else {
                bail!("Cannot split input into point and direction: {}", s);
            };

            let point = point
                .split_terminator(", ")
                .map(str::trim)
                .map(str::parse)
                .collect::<Result<Vec<_>, _>>()?;
            if point.len() != 3 {
                bail!("Incorrect num of dim: {}", point.len());
            }

            let point = point![point[0], point[1], point[2]];

            let direction = direction
                .split_terminator(", ")
                .map(str::trim)
                .map(str::parse)
                .collect::<Result<Vec<_>, _>>()?;
            if direction.len() != 3 {
                bail!("Incorrect num of dim: {}", direction.len());
            }

            let direction = vector![direction[0], direction[1], direction[2]];

            Ok(Self { point, direction })
        }
    }

    fn find_x_y_collisions(input: &str, range: RangeInclusive<f64>) -> Result<usize> {
        let hailstones = input
            .lines()
            .map(str::parse::<Hailstone3>)
            .collect::<Result<Vec<_>>>()?;

        Ok(hailstones
            .iter()
            .array_combinations()
            .filter(|[hailstone, other]| has_x_y_collision_in_range(hailstone, other, range))
            .count())
    }

    fn has_x_y_collision_in_range(
        hailstone: &Hailstone3,
        other: &Hailstone3,
        range: RangeInclusive<f64>,
    ) -> bool {
        // Note: do not attempt to compare x_0 to x_1 and y_0 to y_1. Due to the nature of floating
        // points, the answer will vary wildly depending on chosen precision.

        let coefficients = matrix![
            hailstone.direction.x, -other.direction.x;
            hailstone.direction.y, -other.direction.y
        ];

        let constants = vector![
            other.point.x - hailstone.point.x,
            other.point.y - hailstone.point.y
        ];

        let Some(t) = coefficients.lu().solve(&constants) else {
            return false;
        };

        if t[0].is_sign_negative() || t[1].is_sign_negative() {
            return false;
        }

        let x = hailstone.point.x + t[0] * hailstone.direction.x;
        let y = hailstone.point.y + t[0] * hailstone.direction.y;

        range.contains(&x) && range.contains(&y)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "19, 13, 30 @ -2,  1, -2
18, 19, 22 @ -1, -1, -2
20, 25, 34 @ -2, -2, -4
12, 31, 28 @ -1, -2, -1
20, 19, 15 @  1, -5, -3";

        #[test]
        fn example_1() {
            assert_eq!(find_x_y_collisions(INPUT, (7.0..=27.0).into()).unwrap(), 2);
        }

        #[test]
        #[ignore = "no solution"]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 47);
        }
    }
}
