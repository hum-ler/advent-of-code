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
        str::FromStr,
    };

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<String> {
        let mut points = input.lines().map(str::parse).collect::<Result<Vec<_>>>()?;

        while !contains_line(&points) {
            progress(&mut points);
        }

        Ok(to_display(&points))
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let mut points = input.lines().map(str::parse).collect::<Result<Vec<_>>>()?;

        let mut time = 0;
        while !contains_line(&points) {
            progress(&mut points);
            time += 1;
        }

        Ok(time)
    }

    #[derive(Clone, Copy, Eq, Hash, PartialEq)]
    struct Vector2 {
        x: i32,
        y: i32,
    }

    impl FromStr for Vector2 {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((x, y)) = s.split_once(',') else {
                return Err(anyhow!("Cannot split input into x and y: {}", s));
            };

            let x = x.trim().parse()?;
            let y = y.trim().parse()?;

            Ok(Self { x, y })
        }
    }

    struct Point {
        pos: Vector2,
        velocity: Vector2,
    }

    impl FromStr for Point {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((pos, velocity)) = s
                .strip_prefix("position=<")
                .and_then(|s| s.strip_suffix('>'))
                .and_then(|s| s.split_once("> velocity=<"))
            else {
                return Err(anyhow!("Cannot split input into pos and velocity: {}", s));
            };

            let pos = pos.parse()?;
            let velocity = velocity.parse()?;

            Ok(Self { pos, velocity })
        }
    }

    /// Applies velocities to the positions of the [Point]s.
    fn progress(points: &mut [Point]) {
        points.iter_mut().for_each(|point| {
            point.pos.x += point.velocity.x;
            point.pos.y += point.velocity.y;
        });
    }

    /// Checks whether the [Point]s draw a vertical line of 8 units.
    fn contains_line(points: &[Point]) -> bool {
        let positions = points.iter().map(|point| point.pos).collect::<HashSet<_>>();

        positions.iter().any(|pos| {
            let Vector2 { x, y } = *pos;

            [
                Vector2 { x, y: y + 1 },
                Vector2 { x, y: y + 2 },
                Vector2 { x, y: y + 3 },
                Vector2 { x, y: y + 4 },
                Vector2 { x, y: y + 5 },
                Vector2 { x, y: y + 6 },
                Vector2 { x, y: y + 7 },
            ]
            .into_iter()
            .all(|pos| positions.contains(&pos))
        })
    }

    /// Gets a display string of the [Point] positions.
    fn to_display(points: &[Point]) -> String {
        let positions = points.iter().map(|point| point.pos).collect::<HashSet<_>>();

        let (top_left, bottom_right) = positions.iter().fold(
            (
                Vector2 {
                    x: i32::MAX,
                    y: i32::MAX,
                },
                Vector2 {
                    x: i32::MIN,
                    y: i32::MIN,
                },
            ),
            |acc, pos| {
                (
                    Vector2 {
                        x: min(acc.0.x, pos.x),
                        y: min(acc.0.y, pos.y),
                    },
                    Vector2 {
                        x: max(acc.1.x, pos.x),
                        y: max(acc.1.y, pos.y),
                    },
                )
            },
        );

        let mut display = String::new();
        for y in top_left.y..=bottom_right.y {
            for x in top_left.x..=bottom_right.x {
                if positions.contains(&Vector2 { x, y }) {
                    display.push('#');
                } else {
                    display.push(' ');
                }
            }

            if y != bottom_right.y {
                display.push('\n');
            }
        }

        display
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = "position=< 9,  1> velocity=< 0,  2>
position=< 7,  0> velocity=<-1,  0>
position=< 3, -2> velocity=<-1,  1>
position=< 6, 10> velocity=<-2, -1>
position=< 2, -4> velocity=< 2,  2>
position=<-6, 10> velocity=< 2, -2>
position=< 1,  8> velocity=< 1, -1>
position=< 1,  7> velocity=< 1,  0>
position=<-3, 11> velocity=< 1, -2>
position=< 7,  6> velocity=<-1, -1>
position=<-2,  3> velocity=< 1,  0>
position=<-4,  3> velocity=< 2,  0>
position=<10, -3> velocity=<-1,  1>
position=< 5, 11> velocity=< 1, -2>
position=< 4,  7> velocity=< 0, -1>
position=< 8, -2> velocity=< 0,  1>
position=<15,  0> velocity=<-2,  0>
position=< 1,  6> velocity=< 1,  0>
position=< 8,  9> velocity=< 0, -1>
position=< 3,  3> velocity=<-1,  1>
position=< 0,  5> velocity=< 0, -1>
position=<-2,  2> velocity=< 2,  0>
position=< 5, -2> velocity=< 1,  2>
position=< 1,  4> velocity=< 2,  1>
position=<-2,  7> velocity=< 2, -2>
position=< 3,  6> velocity=<-1, -1>
position=< 5,  0> velocity=< 1,  0>
position=<-6,  0> velocity=< 2,  0>
position=< 5,  9> velocity=< 1, -2>
position=<14,  7> velocity=<-2,  0>
position=<-3,  6> velocity=< 2, -1>";

            // The surrounding '@'s are a workaround for the editor's trim trailing whitespace.
            let output = r"@#   #  ###@
@#   #   # @
@#   #   # @
@#####   # @
@#   #   # @
@#   #   # @
@#   #   # @
@#   #  ###@"
                .lines()
                .map(|line| line.trim_matches('@'))
                .collect::<Vec<_>>()
                .join("\n");

            assert_eq!(part_1(input).unwrap(), output);
        }

        #[test]
        fn example_2() {
            let input = "position=< 9,  1> velocity=< 0,  2>
position=< 7,  0> velocity=<-1,  0>
position=< 3, -2> velocity=<-1,  1>
position=< 6, 10> velocity=<-2, -1>
position=< 2, -4> velocity=< 2,  2>
position=<-6, 10> velocity=< 2, -2>
position=< 1,  8> velocity=< 1, -1>
position=< 1,  7> velocity=< 1,  0>
position=<-3, 11> velocity=< 1, -2>
position=< 7,  6> velocity=<-1, -1>
position=<-2,  3> velocity=< 1,  0>
position=<-4,  3> velocity=< 2,  0>
position=<10, -3> velocity=<-1,  1>
position=< 5, 11> velocity=< 1, -2>
position=< 4,  7> velocity=< 0, -1>
position=< 8, -2> velocity=< 0,  1>
position=<15,  0> velocity=<-2,  0>
position=< 1,  6> velocity=< 1,  0>
position=< 8,  9> velocity=< 0, -1>
position=< 3,  3> velocity=<-1,  1>
position=< 0,  5> velocity=< 0, -1>
position=<-2,  2> velocity=< 2,  0>
position=< 5, -2> velocity=< 1,  2>
position=< 1,  4> velocity=< 2,  1>
position=<-2,  7> velocity=< 2, -2>
position=< 3,  6> velocity=<-1, -1>
position=< 5,  0> velocity=< 1,  0>
position=<-6,  0> velocity=< 2,  0>
position=< 5,  9> velocity=< 1, -2>
position=<14,  7> velocity=<-2,  0>
position=<-3,  6> velocity=< 2, -1>";

            assert_eq!(part_2(input).unwrap(), 3);
        }
    }
}
