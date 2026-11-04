use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{array::from_fn, range::RangeInclusive, str::FromStr};

    use anyhow::{Result, anyhow, bail};
    use itertools::Itertools;
    use nalgebra::{Point3, Scalar, Vector3, matrix, point, vector};
    use z3::{
        SatResult, Solver,
        ast::{Ast, Int},
    };

    pub(super) fn part_1(input: &str) -> Result<usize> {
        // L_n: P_n + t_n * v_n
        // L_m: P_n + t_m * v_m
        //
        // At the intersection:
        //          P_n + t_n * v_n = P_m + t_m * v_m
        // => v_n * t_n - v_m * t_m = P_m - P_n
        //
        // Solve for t_n and t_m, where t_n, t_m >= 0;
        // and that:
        //   x = P_n.x + t_n * v_n.x
        //   y = P_n.y + t_n * v_n.y
        // where lower_bound <= x, y <= upper_bound.

        find_x_y_collisions(input, (200000000000000.0..=400000000000000.0).into())
    }

    pub(super) fn part_2(input: &str) -> Result<i64> {
        // L_rock: P + t * v, t >= 0
        //
        // Let P = (P.x P.y P.z), v = (v.x v.y v.z).

        let hailstones = input
            .lines()
            .map(str::parse::<Hailstone3<i64>>)
            .collect::<Result<Vec<_>>>()?;

        let px = Int::new_const("px");
        let py = Int::new_const("py");
        let pz = Int::new_const("pz");
        let vx = Int::new_const("vx");
        let vy = Int::new_const("vy");
        let vz = Int::new_const("vz");

        let solver = Solver::new();

        let t: [Int; 3] = from_fn(|_| {
            let t = Int::fresh_const("t");

            solver.assert(t.gt(Int::from(0)));

            t
        });
        solver.assert(Int::distinct(&t));

        for (index, hailstone) in hailstones.iter().take(3).enumerate() {
            solver.assert(
                (Int::from(hailstone.point.x) + &t[index] * Int::from(hailstone.direction.x))
                    .eq(&px + &t[index] * &vx),
            );
            solver.assert(
                (Int::from(hailstone.point.y) + &t[index] * Int::from(hailstone.direction.y))
                    .eq(&py + &t[index] * &vy),
            );
            solver.assert(
                (Int::from(hailstone.point.z) + &t[index] * Int::from(hailstone.direction.z))
                    .eq(&pz + &t[index] * &vz),
            );
        }

        if let SatResult::Sat = solver.check()
            && let Some(model) = solver.get_model()
            && let Some(x) = model.eval(&px, true).and_then(|d| d.as_i64())
            && let Some(y) = model.eval(&py, true).and_then(|d| d.as_i64())
            && let Some(z) = model.eval(&pz, true).and_then(|d| d.as_i64())
        {
            Ok(x + y + z)
        } else {
            Err(anyhow!("Cannot find a solution"))
        }
    }

    struct Hailstone3<T>
    where
        T: Copy + FromStr + Scalar,
        anyhow::Error: From<T::Err>,
    {
        point: Point3<T>,
        direction: Vector3<T>,
    }

    impl<T> FromStr for Hailstone3<T>
    where
        T: Copy + FromStr + Scalar,
        anyhow::Error: From<T::Err>,
    {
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
            .map(str::parse::<Hailstone3<f64>>)
            .collect::<Result<Vec<_>>>()?;

        Ok(hailstones
            .iter()
            .array_combinations()
            .filter(|[hailstone, other]| has_x_y_collision_in_range(hailstone, other, range))
            .count())
    }

    fn has_x_y_collision_in_range(
        hailstone: &Hailstone3<f64>,
        other: &Hailstone3<f64>,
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
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 47);
        }
    }
}
