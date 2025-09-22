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
        cmp::Ordering,
        collections::HashMap,
        ops::{Add, AddAssign, Mul},
        str::FromStr,
    };

    use anyhow::{Result, anyhow};
    use itertools::Itertools;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        // Let's observe the pos of the particles over time:
        //    t |                    p |           v |    a
        // ---: | -------------------: | ----------: | ---:
        //    0 | p_0                  | v_0         |  a_0
        //    1 | p_0 +   v_0 +    a_0 | v_0 +   a_0 |  a_0
        //    2 | p_0 + 2 v_0 +  3 a_0 | v_0 + 2 a_0 |  a_0
        //    3 | p_0 + 3 v_0 +  6 a_0 | v_0 + 3 a_0 |  a_0
        //    4 | p_0 + 4 v_0 + 10 a_0 | v_0 + 4 a_0 |  a_0
        //    5 | p_0 + 5 v_0 + 15 a_0 | v_0 + 5 a_0 |  a_0
        //    6 | p_0 + 6 v_0 + 21 a_0 | v_0 + 6 a_0 |  a_0
        //
        // The formula for p_t = p_0 + t v_0 + (1/2)(t (t + 1)) a_0, where the factor of a_0 is
        // the triangular number.
        //
        // Rearranging the quadratic formula:
        //   p(t) = (1/2) a_0 t^2 + ((1/2) a_0 + v_0) t + p_0
        //
        // So, as t approaches positive inf, the coefficient for t^2 takes precedence, followed by
        // the coefficient for t, then p_0.

        let particles = input
            .lines()
            .map(str::parse::<Particle>)
            .collect::<Result<Vec<_>>>()?;

        // Find the eventual nearest particle.
        particles
            .iter()
            .position_min_by(|a, b| {
                match a.a.magnitude().cmp(&b.a.magnitude()) {
                    Ordering::Equal => {}
                    ord => return ord,
                }

                match (a.a + 2 * a.v)
                    .magnitude()
                    .cmp(&(b.a + 2 * b.v).magnitude())
                {
                    Ordering::Equal => {}
                    ord => return ord,
                }

                a.p.magnitude().cmp(&b.p.magnitude())
            })
            .ok_or(anyhow!("Cannot find index of eventual nearest particle"))
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let mut particles = input
            .lines()
            .map(str::parse::<Particle>)
            .collect::<Result<Vec<_>>>()?;

        // Simulate movement until the count of particles becomes stable.
        let mut particles_left = [None; 100]; // record the last 100 counts
        let mut tick = 0;
        loop {
            // Tick and collect the particle positions.
            let mut positions: HashMap<Vector3, Vec<usize>> = Default::default();
            particles
                .iter_mut()
                .enumerate()
                .for_each(|(index, particle)| {
                    particle.tick();
                    positions.entry(particle.p).or_default().push(index);
                });

            // Remove particles that have collided.
            positions
                .into_values()
                .filter(|vec| vec.len() > 1) // pos occupied by more than one particle
                .flatten()
                .sorted()
                .rev()
                .for_each(|index| {
                    particles.remove(index);
                });

            // Record the count of the remaining particles.
            let len = particles.len();
            particles_left[tick % 100] = Some(len);
            tick += 1;

            // Return the count once it is stable.
            if len < 2
                || particles_left
                    .iter()
                    .all(|value| *value == particles_left[0])
            {
                return Ok(len);
            }
        }
    }

    #[derive(Clone, Copy, Eq, Hash, PartialEq)]
    struct Vector3 {
        x: i32,
        y: i32,
        z: i32,
    }

    impl FromStr for Vector3 {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let values = s
                .split_terminator(',')
                .map(str::parse)
                .collect::<Result<Vec<_>, _>>()?;

            if values.len() != 3 {
                return Err(anyhow!("Invalid Vector3: {}", s));
            }

            Ok(Self {
                x: values[0],
                y: values[1],
                z: values[2],
            })
        }
    }

    impl Add for Vector3 {
        type Output = Self;

        fn add(self, rhs: Self) -> Self::Output {
            Self {
                x: self.x + rhs.x,
                y: self.y + rhs.y,
                z: self.z + rhs.z,
            }
        }
    }

    impl AddAssign for Vector3 {
        fn add_assign(&mut self, rhs: Self) {
            self.x += rhs.x;
            self.y += rhs.y;
            self.z += rhs.z;
        }
    }

    impl Mul<i32> for Vector3 {
        type Output = Self;

        fn mul(self, rhs: i32) -> Self::Output {
            Self {
                x: self.x * rhs,
                y: self.y * rhs,
                z: self.z * rhs,
            }
        }
    }

    impl Mul<Vector3> for i32 {
        type Output = Vector3;

        fn mul(self, rhs: Vector3) -> Self::Output {
            Vector3 {
                x: rhs.x * self,
                y: rhs.y * self,
                z: rhs.z * self,
            }
        }
    }

    impl Vector3 {
        fn magnitude(&self) -> u32 {
            self.x.unsigned_abs() + self.y.unsigned_abs() + self.z.unsigned_abs()
        }
    }

    struct Particle {
        p: Vector3,
        v: Vector3,
        a: Vector3,
    }

    impl FromStr for Particle {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let vectors = s.split_terminator(", ").collect::<Vec<_>>();
            if vectors.len() != 3
                || !vectors[0].starts_with("p=<")
                || !vectors[1].starts_with("v=<")
                || !vectors[2].starts_with("a=<")
            {
                return Err(anyhow!("Invalid particle: {}", s));
            }

            let Some(Ok(p_0)) = vectors[0]
                .strip_prefix("p=<")
                .and_then(|s| s.strip_suffix('>'))
                .map(|s| s.trim().parse())
            else {
                return Err(anyhow!("Invalid p_0: {}", vectors[0]));
            };
            let Some(Ok(v_0)) = vectors[1]
                .strip_prefix("v=<")
                .and_then(|s| s.strip_suffix('>'))
                .map(|s| s.trim().parse())
            else {
                return Err(anyhow!("Invalid v_0: {}", vectors[1]));
            };
            let Some(Ok(a_0)) = vectors[2]
                .strip_prefix("a=<")
                .and_then(|s| s.strip_suffix('>'))
                .map(|s| s.trim().parse())
            else {
                return Err(anyhow!("Invalid a_0: {}", vectors[2]));
            };

            Ok(Self {
                p: p_0,
                v: v_0,
                a: a_0,
            })
        }
    }

    impl Particle {
        fn tick(&mut self) {
            self.v += self.a;
            self.p += self.v;
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"p=< 3,0,0>, v=< 2,0,0>, a=<-1,0,0>
p=< 4,0,0>, v=< 0,0,0>, a=<-2,0,0>";

            assert_eq!(part_1(input).unwrap(), 0);
        }

        #[test]
        fn example_2() {
            let input = r"p=<-6,0,0>, v=< 3,0,0>, a=< 0,0,0>
p=<-4,0,0>, v=< 2,0,0>, a=< 0,0,0>
p=<-2,0,0>, v=< 1,0,0>, a=< 0,0,0>
p=< 3,0,0>, v=<-1,0,0>, a=< 0,0,0>";

            assert_eq!(part_2(input).unwrap(), 1);
        }
    }
}
