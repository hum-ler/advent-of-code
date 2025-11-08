use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{cmp::Ordering, str::FromStr};

    use anyhow::{Context, Result};
    use itertools::Itertools;

    pub(super) fn part_1(input: &str) -> Result<u32> {
        simulate(input, 1000)
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        // There are 2 things that help us to find the cycle:
        //  (i) The velocity at the start is 0, so that is what we are looking for.
        // (ii) Each dimension of the velocity changes independently from the other 2 axes.
        //
        // By simulating the change of the velocities in a single axis, we can observe that the
        // value oscillates by starting from 0, swinging out in one direction, returning to 0,
        // swinging in the opposite direction, and then returning to 0 again.
        //
        // We can simulate each axis independently to find out how long it takes for the velocities
        // to return to 0. This is half a cycle for this axis.

        let moons = parse_input_into_moons(input)?;

        // Find the cycles for each dimension.
        let x_pos = moons
            .iter()
            .map(|moon| moon.pos.x)
            .collect_array()
            .context("Incorrect num of moons")?;
        let x_cycle = find_cycle(x_pos);

        let y_pos = moons
            .iter()
            .map(|moon| moon.pos.y)
            .collect_array()
            .context("Incorrect num of moons")?;
        let y_cycle = find_cycle(y_pos);

        let z_pos = moons
            .iter()
            .map(|moon| moon.pos.z)
            .collect_array()
            .context("Incorrect num of moons")?;
        let z_cycle = find_cycle(z_pos);

        // Combine the cycles.
        Ok(lcm(lcm(x_cycle, y_cycle), z_cycle))
    }

    #[derive(Clone, Copy, Default)]
    struct Vector3 {
        x: i32,
        y: i32,
        z: i32,
    }

    #[derive(Clone, Copy, Default)]
    struct Moon {
        pos: Vector3,
        velocity: Vector3,
    }

    impl FromStr for Moon {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let (x, y_z) = s
                .strip_prefix("<x=")
                .and_then(|s| s.strip_suffix('>'))
                .and_then(|s| s.split_once(", y="))
                .with_context(|| format!("Cannot extract x from input: {}", s))?;

            let (y, z) = y_z
                .split_once(", z=")
                .with_context(|| format!("Cannot split input into y and z: {}", y_z))?;

            let x = x.parse()?;
            let y = y.parse()?;
            let z = z.parse()?;

            Ok(Self {
                pos: Vector3 { x, y, z },
                ..Default::default()
            })
        }
    }

    impl Moon {
        fn energy(&self) -> u32 {
            (self.pos.x.unsigned_abs() + self.pos.y.unsigned_abs() + self.pos.z.unsigned_abs())
                * (self.velocity.x.unsigned_abs()
                    + self.velocity.y.unsigned_abs()
                    + self.velocity.z.unsigned_abs())
        }
    }

    const MOON_COUNT: usize = 4;
    type Moons = [Moon; MOON_COUNT];

    fn parse_input_into_moons(input: &str) -> Result<Moons> {
        input
            .lines()
            .map(str::parse)
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .collect_array()
            .context("Incorrect num of moons")
    }

    fn step(moons: &mut Moons) {
        // Apply gravity.
        (0..MOON_COUNT)
            .tuple_combinations()
            .for_each(|(index_1, index_2)| {
                match moons[index_1].pos.x.cmp(&moons[index_2].pos.x) {
                    Ordering::Less => {
                        moons[index_1].velocity.x += 1;
                        moons[index_2].velocity.x -= 1;
                    }
                    Ordering::Greater => {
                        moons[index_1].velocity.x -= 1;
                        moons[index_2].velocity.x += 1;
                    }
                    Ordering::Equal => {}
                }

                match moons[index_1].pos.y.cmp(&moons[index_2].pos.y) {
                    Ordering::Less => {
                        moons[index_1].velocity.y += 1;
                        moons[index_2].velocity.y -= 1;
                    }
                    Ordering::Greater => {
                        moons[index_1].velocity.y -= 1;
                        moons[index_2].velocity.y += 1;
                    }
                    Ordering::Equal => {}
                }

                match moons[index_1].pos.z.cmp(&moons[index_2].pos.z) {
                    Ordering::Less => {
                        moons[index_1].velocity.z += 1;
                        moons[index_2].velocity.z -= 1;
                    }
                    Ordering::Greater => {
                        moons[index_1].velocity.z -= 1;
                        moons[index_2].velocity.z += 1;
                    }
                    Ordering::Equal => {}
                }
            });

        // Apply velocity.
        moons.iter_mut().for_each(|moon| {
            moon.pos.x += moon.velocity.x;
            moon.pos.y += moon.velocity.y;
            moon.pos.z += moon.velocity.z;
        });
    }

    /// Simulates moon movement for the specific num of steps.
    fn simulate(input: &str, steps: usize) -> Result<u32> {
        let mut moons = parse_input_into_moons(input)?;

        for _ in 0..steps {
            step(&mut moons);
        }

        Ok(moons.iter().map(Moon::energy).sum())
    }

    /// Finds the len of the cycle for velocities to oscillate back to 0.
    fn find_cycle(mut axis_pos: [i32; 4]) -> usize {
        let mut axis_velocity = [0; 4];

        let mut half_cycle = 0;
        loop {
            // Apply gravity.
            (0..MOON_COUNT)
                .tuple_combinations()
                .for_each(
                    |(index_1, index_2)| match axis_pos[index_1].cmp(&axis_pos[index_2]) {
                        Ordering::Less => {
                            axis_velocity[index_1] += 1;
                            axis_velocity[index_2] -= 1;
                        }
                        Ordering::Greater => {
                            axis_velocity[index_1] -= 1;
                            axis_velocity[index_2] += 1;
                        }
                        Ordering::Equal => {}
                    },
                );

            // Apply velocity.
            axis_velocity.iter().enumerate().for_each(|(index, value)| {
                axis_pos[index] += value;
            });

            half_cycle += 1;
            if axis_velocity.iter().all(|value| *value == 0) {
                break;
            }
        }

        half_cycle * 2
    }

    fn gcd(mut a: usize, mut b: usize) -> usize {
        assert!(a > 0);
        assert!(b > 0);

        while b != 0 {
            (a, b) = (b, a % b);
        }

        a
    }

    fn lcm(a: usize, b: usize) -> usize {
        assert!(a > 0);
        assert!(b > 0);

        a * b / gcd(a, b)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1_a() {
            let input = r"<x=-1, y=0, z=2>
<x=2, y=-10, z=-7>
<x=4, y=-8, z=8>
<x=3, y=5, z=-1>";

            assert_eq!(simulate(input, 10).unwrap(), 179);
        }

        #[test]
        fn example_1_b() {
            let input = r"<x=-8, y=-10, z=0>
<x=5, y=5, z=10>
<x=2, y=-7, z=3>
<x=9, y=-8, z=-3>";

            assert_eq!(simulate(input, 100).unwrap(), 1940);
        }

        #[test]
        fn example_2_a() {
            let input = r"<x=-1, y=0, z=2>
<x=2, y=-10, z=-7>
<x=4, y=-8, z=8>
<x=3, y=5, z=-1>";

            assert_eq!(part_2(input).unwrap(), 2772);
        }

        #[test]
        fn example_2_b() {
            let input = r"<x=-8, y=-10, z=0>
<x=5, y=5, z=10>
<x=2, y=-7, z=3>
<x=9, y=-8, z=-3>";

            assert_eq!(part_2(input).unwrap(), 4686774924);
        }
    }
}
