use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::range::Range;

    use anyhow::{Result, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        simulate(input, (101, 103))
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let robots = input
            .lines()
            .map(str::parse::<Robot>)
            .collect::<Result<Vec<_>>>()?;

        Ok(find_anomaly(robots, (101, 103)))
    }

    /// (x, y)
    type Pos = (u8, u8);

    /// (delta_x, delta_y)
    type Velocity = (i8, i8);

    /// (width, height)
    type Bathroom = (u8, u8);

    struct Robot {
        pos: Pos,
        velocity: Velocity,
    }

    impl std::str::FromStr for Robot {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((pos, velocity)) = s.strip_prefix("p=").and_then(|s| s.split_once(" v="))
            else {
                bail!("Cannot split input into pos and velocity: {}", s);
            };

            let Some((x, y)) = pos.split_once(',') else {
                bail!("Cannot split input into x and y: {}", pos);
            };
            let x = x.parse()?;
            let y = y.parse()?;
            let pos = (x, y);

            let Some((x, y)) = velocity.split_once(',') else {
                bail!("Cannot split input into x and y: {}", velocity);
            };
            let x = x.parse()?;
            let y = y.parse()?;
            let velocity = (x, y);

            Ok(Self { pos, velocity })
        }
    }

    impl Robot {
        fn run(&mut self, bathroom: Bathroom) {
            let x = self
                .pos
                .0
                .checked_add_signed(self.velocity.0)
                .map(|x| x % bathroom.0)
                .or((bathroom.0 + self.pos.0).checked_add_signed(self.velocity.0))
                .expect("Cannot calculate new x");
            let y = self
                .pos
                .1
                .checked_add_signed(self.velocity.1)
                .map(|y| y % bathroom.1)
                .or((bathroom.1 + self.pos.1).checked_add_signed(self.velocity.1))
                .expect("Cannot calculate new y");

            self.pos = (x, y);
        }

        fn simulate(&mut self, bathroom: Bathroom, seconds: usize) {
            for _ in 0..seconds {
                self.run(bathroom);
            }
        }
    }

    fn simulate(input: &str, bathroom: Bathroom) -> Result<usize> {
        let mut robots = input
            .lines()
            .map(str::parse::<Robot>)
            .collect::<Result<Vec<_>>>()?;

        robots
            .iter_mut()
            .for_each(|robot| robot.simulate(bathroom, 100));

        Ok(safety_factor(&robots, bathroom))
    }

    fn safety_factor(robots: &[Robot], bathroom: Bathroom) -> usize {
        get_quadrant_ranges(bathroom)
            .into_iter()
            .map(|(x_range, y_range)| {
                robots
                    .iter()
                    .filter(|robot| {
                        x_range.contains(&robot.pos.0) && y_range.contains(&robot.pos.1)
                    })
                    .count()
            })
            .product()
    }

    fn get_quadrant_ranges(bathroom: Bathroom) -> [(Range<u8>, Range<u8>); 4] {
        assert!(bathroom.0 & 1 == 1);
        assert!(bathroom.1 & 1 == 1);

        [
            ((0..bathroom.0 / 2).into(), (0..bathroom.1 / 2).into()),
            (
                (bathroom.0 / 2 + 1..bathroom.0).into(),
                (0..bathroom.1 / 2).into(),
            ),
            (
                (0..bathroom.0 / 2).into(),
                (bathroom.1 / 2 + 1..bathroom.1).into(),
            ),
            (
                (bathroom.0 / 2 + 1..bathroom.0).into(),
                (bathroom.1 / 2 + 1..bathroom.1).into(),
            ),
        ]
    }

    /// Finds the seconds elapsed when the safety factor shows a notable deviation from the norm.
    fn find_anomaly(mut robots: Vec<Robot>, bathroom: Bathroom) -> usize {
        // Set a baseline using 500 seconds.
        let baseline = (0..500)
            .map(|_| {
                robots.iter_mut().for_each(|robot| robot.run(bathroom));

                safety_factor(&robots, bathroom)
            })
            .sum::<usize>() as f64
            / 500.0;

        let mut seconds = 500;
        let mut ratio = 1.0;

        // baseline ± 0.6. This margin takes a bit of trial and error to eliminate false positives.
        while (0.4..1.6).contains(&ratio) {
            robots.iter_mut().for_each(|robot| robot.run(bathroom));

            seconds += 1;
            ratio = safety_factor(&robots, bathroom) as f64 / baseline;
        }

        seconds
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = "p=0,4 v=3,-3
p=6,3 v=-1,-3
p=10,3 v=-1,2
p=2,0 v=2,-1
p=0,0 v=1,3
p=3,0 v=-2,-2
p=7,6 v=-1,-3
p=3,0 v=-1,-2
p=9,3 v=2,3
p=7,3 v=-1,2
p=2,4 v=2,-3
p=9,5 v=-3,-3";

            assert_eq!(simulate(input, (11, 7)).unwrap(), 12);
        }
    }
}
