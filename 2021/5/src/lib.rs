use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{cmp::Ordering, collections::HashMap, str::FromStr};

    use anyhow::{Result, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let lines = input
            .lines()
            .map(str::parse::<Line>)
            .collect::<Result<Vec<_>>>()?;

        let mut points: HashMap<Point, u32> = Default::default();

        lines
            .into_iter()
            .filter(|line| !line.is_diagonal())
            .for_each(|line| {
                line.points().for_each(|point| {
                    *points.entry(point).or_default() += 1;
                })
            });

        Ok(points.into_values().filter(|value| *value >= 2).count())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let lines = input
            .lines()
            .map(str::parse::<Line>)
            .collect::<Result<Vec<_>>>()?;

        let mut points: HashMap<Point, u32> = Default::default();

        lines.into_iter().for_each(|line| {
            line.points().for_each(|point| {
                *points.entry(point).or_default() += 1;
            })
        });

        Ok(points.into_values().filter(|value| *value >= 2).count())
    }

    /// (x, y)
    type Point = (u32, u32);

    struct Line {
        start: Point,
        end: Point,
    }

    impl FromStr for Line {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((start, end)) = s.split_once(" -> ") else {
                bail!("Cannot split input into start and end: {}", s);
            };

            let Some((x1, y1)) = start.split_once(',') else {
                bail!("Cannot split input into x1 and y1: {}", start);
            };
            let x1 = x1.parse()?;
            let y1 = y1.parse()?;
            let start = (x1, y1);

            let Some((x2, y2)) = end.split_once(',') else {
                bail!("Cannot split input into x2 and y2: {}", end);
            };
            let x2 = x2.parse()?;
            let y2 = y2.parse()?;
            let end = (x2, y2);

            if start == end {
                bail!("Invalid input (Line is actually a Point): {}", s);
            }

            Ok(Self { start, end })
        }
    }

    impl Line {
        fn is_diagonal(&self) -> bool {
            let (x1, y1) = self.start;
            let (x2, y2) = self.end;

            !(x1 == x2 || y1 == y2)
        }

        fn points(&self) -> impl Iterator<Item = Point> {
            let (x1, y1) = self.start;
            let (x2, y2) = self.end;

            let x_iter: Box<dyn Iterator<Item = u32>> = match x1.cmp(&x2) {
                Ordering::Less => Box::new(x1..=x2),
                Ordering::Equal => Box::new([x1].into_iter().cycle()),
                Ordering::Greater => Box::new((x2..=x1).rev()),
            };
            let y_iter: Box<dyn Iterator<Item = u32>> = match y1.cmp(&y2) {
                Ordering::Less => Box::new(y1..=y2),
                Ordering::Equal => Box::new([y1].into_iter().cycle()),
                Ordering::Greater => Box::new((y2..=y1).rev()),
            };

            x_iter.zip(y_iter)
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"0,9 -> 5,9
8,0 -> 0,8
9,4 -> 3,4
2,2 -> 2,1
7,0 -> 7,4
6,4 -> 2,0
0,9 -> 2,9
3,4 -> 1,4
0,0 -> 8,8
5,5 -> 8,2";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 5);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 12);
        }
    }
}
