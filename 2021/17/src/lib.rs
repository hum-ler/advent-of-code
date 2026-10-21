use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{cmp::Ordering, range::RangeInclusive};

    use anyhow::{Result, bail};

    pub(super) fn part_1(input: &str) -> Result<i32> {
        // Since the x- and y-directions are orthogonal, we can test the velocities independently.
        //
        // For this part, we only need to work out the max y pos.
        //
        // 1. y-range for target area is entirely -ve => we only need to consider +ve y (as we are
        //    optimising for max-y).
        // 2. Since delta-y is a constant -1:
        //     i. the probe returns to the x-axis at time 2y;
        //    ii. the velocity as we drop pass the x-axis is -y.
        // 3. To max the abs value of y, we set y_max + 1 <= abs(y-range.min()):
        //
        //               ↑
        //      |-y_max| |
        //               |
        //               ↓
        //           -------------- x-axis (y = 0)
        //               ↑
        //  |-y_max - 1| |
        //               |
        //               |  ------- y-range.max()
        //               |    ↑
        //               |    |  y-range
        //               ↓    ↓
        //           -------------- y-range.min()
        //
        // 4. max-y === sum of {y_max, y_max - 1, y_max - 2, ..., 1} === y_max (y_max + 1) / 2

        let target_area = input.parse::<TargetArea>()?;

        let Some(y_max) = target_area.y_range.start.abs().checked_sub(1) else {
            bail!("Cannot calculate y_max");
        };

        Ok(y_max * (y_max + 1) / 2)
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        // For part 2, the time taken for flight links the x- and y-dimensions together.
        //
        // We can intuitively derive the range for x (target area is +ve): 1 <= x <= x-range.max().
        // Similarly for the range for y (target area is -ve): y-range.min() <= y <= y_max (part 1).

        let target_area = input.parse::<TargetArea>()?;

        let y_min = target_area.y_range.start;
        let Some(y_max) = target_area.y_range.start.abs().checked_sub(1) else {
            bail!("Cannot calculate y_max");
        };

        let x_min = 1;
        let x_max = target_area.x_range.last;

        Ok((x_min..=x_max)
            .flat_map(|x| {
                (y_min..=y_max)
                    .filter(|y| target_area.simulate_from_origin(&(x, *y)).is_some())
                    .collect::<Vec<_>>() // workaround move
            })
            .count())
    }

    /// (x, y)
    type Vector2 = (i32, i32);
    type Pos = Vector2;
    type Velocity = Vector2;

    const ORIGIN: Pos = (0, 0);

    struct TargetArea {
        x_range: RangeInclusive<i32>,
        y_range: RangeInclusive<i32>,
    }

    impl std::str::FromStr for TargetArea {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((x_range, y_range)) = s
                .strip_prefix("target area: x=")
                .and_then(|s| s.split_once(", y="))
            else {
                bail!("Cannot split input into x-range and y-range: {}", s);
            };

            let Some((x_start, x_last)) = x_range.split_once("..") else {
                bail!("Cannot split input into x-start and x-last: {}", x_range);
            };
            let x_start = x_start.parse()?;
            let x_last = x_last.parse()?;
            let x_range = (x_start..=x_last).into();

            let Some((y_start, y_last)) = y_range.split_once("..") else {
                bail!("Cannot split input into y-start and y-last: {}", y_range);
            };
            let y_start = y_start.parse()?;
            let y_last = y_last.parse()?;
            let y_range = (y_start..=y_last).into();

            Ok(Self { x_range, y_range })
        }
    }

    impl TargetArea {
        /// Simulates the flight of the probe, beginning at origin (0, 0), with the given init
        /// velocity.
        ///
        /// Returns the time taken for the probe to hit the [TargetArea], or None if probe misses
        /// the target area entirely.
        fn simulate_from_origin(&self, init_velocity: &Velocity) -> Option<u32> {
            if self.contains(&ORIGIN) {
                return Some(0);
            }
            if self.is_beyond_reach(&ORIGIN) {
                return None;
            }

            let mut time = 1;
            let mut velocity = *init_velocity;
            let mut pos = (0, 0);

            while !self.is_beyond_reach(&pos) {
                if self.contains(&pos) {
                    return Some(time);
                }

                time += 1;
                pos.0 += velocity.0;
                pos.1 += velocity.1;
                velocity.0 = match velocity.0.cmp(&0) {
                    Ordering::Less => velocity.0 + 1, // this arm is unreachable
                    Ordering::Equal => velocity.0,
                    Ordering::Greater => velocity.0 - 1,
                };
                velocity.1 -= 1;
            }

            None
        }

        /// Checks whether the given [Pos] is within the [TargetArea].
        fn contains(&self, pos: &Pos) -> bool {
            self.x_range.contains(&pos.0) && self.y_range.contains(&pos.1)
        }

        /// Checks whether the given probe [Pos] has already travelled too far to hit the
        /// [TargetArea].
        fn is_beyond_reach(&self, probe: &Pos) -> bool {
            probe.0 > self.x_range.last || probe.1 < self.y_range.start
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("target area: x=20..30, y=-10..-5").unwrap(), 45);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2("target area: x=20..30, y=-10..-5").unwrap(), 112);
        }
    }
}
