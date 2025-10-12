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
        ops::RangeInclusive,
    };

    use anyhow::{Result, anyhow};
    use itertools::Itertools;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        // The clay obstacles are always a U-shape or a rectangle.

        let clay = parse_input_into_clay(input)?;
        let y_range = y_range_inclusive(&clay);

        let mut flowing_water = HashSet::new();
        let mut pooled_water = HashSet::new();
        simulate(
            (500, y_range.start() - 1),
            &clay,
            &mut flowing_water,
            &mut pooled_water,
            y_range,
        );

        Ok(flowing_water.len() + pooled_water.len())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let clay = parse_input_into_clay(input)?;
        let y_range = y_range_inclusive(&clay);

        let mut flowing_water = HashSet::new();
        let mut pooled_water = HashSet::new();

        simulate(
            (500, y_range.start() - 1),
            &clay,
            &mut flowing_water,
            &mut pooled_water,
            y_range,
        );

        Ok(pooled_water.len())
    }

    /// (x, y)
    type Pos = (usize, usize);

    fn parse_input_into_clay(input: &str) -> Result<HashSet<Pos>> {
        input
            .lines()
            .map(|line| {
                if line.starts_with("x=") {
                    let Some((x, y)) = line.strip_prefix("x=").and_then(|s| s.split_once(", y="))
                    else {
                        return Err(anyhow!("Cannot split input into x and y: {}", line));
                    };

                    let Some((start, end)) = y.split_once("..") else {
                        return Err(anyhow!("Cannot split input into start and end: {}", y));
                    };

                    let x = x.parse()?;
                    let start = start.parse()?;
                    let end = end.parse()?;

                    Ok((start..=end).map(|y| (x, y)).collect::<Vec<_>>())
                } else if line.starts_with("y=") {
                    let Some((y, x)) = line.strip_prefix("y=").and_then(|s| s.split_once(", x="))
                    else {
                        return Err(anyhow!("Cannot split input into y and x: {}", line));
                    };

                    let Some((start, end)) = x.split_once("..") else {
                        return Err(anyhow!("Cannot split input into start and end: {}", y));
                    };

                    let y = y.parse()?;
                    let start = start.parse()?;
                    let end = end.parse()?;

                    Ok((start..=end).map(|x| (x, y)).collect::<Vec<_>>())
                } else {
                    Err(anyhow!("Invalid line: {}", line))
                }
            })
            .flatten_ok()
            .collect()
    }

    /// Finds the range of y values that matter.
    fn y_range_inclusive(clay: &HashSet<Pos>) -> RangeInclusive<usize> {
        let (start, end) = clay.iter().fold((usize::MAX, usize::MIN), |acc, pos| {
            (min(acc.0, pos.1), max(acc.1, pos.1))
        });

        start..=end
    }

    fn simulate(
        from: Pos,
        clay: &HashSet<Pos>,
        flowing_water: &mut HashSet<Pos>,
        pooled_water: &mut HashSet<Pos>,
        y_range: RangeInclusive<usize>,
    ) {
        let mut drops = vec![from];
        while let Some(pos) = drops.pop() {
            drops.extend(drop(
                pos,
                clay,
                flowing_water,
                pooled_water,
                y_range.clone(),
            ));
        }

        // Flowing water may be replaced by pooled water in later drops.
        flowing_water.retain(|pos| !pooled_water.contains(pos));
    }

    fn drop(
        from: Pos,
        clay: &HashSet<Pos>,
        flowing_water: &mut HashSet<Pos>,
        pooled_water: &mut HashSet<Pos>,
        y_range: RangeInclusive<usize>,
    ) -> Vec<Pos> {
        let (x, mut y) = from;

        loop {
            y += 1;
            if !y_range.contains(&y)
                || clay.contains(&(x, y))
                || flowing_water.contains(&(x, y))
                || pooled_water.contains(&(x, y))
            {
                break;
            }
        }

        let overflows = if clay.contains(&(x, y)) || pooled_water.contains(&(x, y)) {
            loop {
                y -= 1;

                // (x, y) can go above from, check that y stays within range.
                if y < y_range.start() - 1 {
                    unreachable!("y is out of bounds: {}", y);
                }

                match (
                    find_left_end((x, y), clay, pooled_water),
                    find_right_end((x, y), clay, pooled_water),
                ) {
                    (FlowEnd::BeforeWall(left_end), FlowEnd::BeforeWall(right_end)) => {
                        (left_end.0..=right_end.0).for_each(|x| {
                            pooled_water.insert((x, y));
                        });
                    }
                    (FlowEnd::Overflow(left_overflow), FlowEnd::Overflow(right_overflow)) => {
                        (left_overflow.0..=right_overflow.0).for_each(|x| {
                            flowing_water.insert((x, y));
                        });

                        break vec![left_overflow, right_overflow];
                    }
                    (FlowEnd::Overflow(left_overflow), FlowEnd::BeforeWall(right_end)) => {
                        (left_overflow.0..=right_end.0).for_each(|x| {
                            flowing_water.insert((x, y));
                        });

                        break vec![left_overflow];
                    }
                    (FlowEnd::BeforeWall(left_end), FlowEnd::Overflow(right_overflow)) => {
                        (left_end.0..=right_overflow.0).for_each(|x| {
                            flowing_water.insert((x, y));
                        });

                        break vec![right_overflow];
                    }
                }
            }
        } else {
            Vec::new()
        };

        // If from is above (x, y - 1), fill in the vertical line.
        (from.1 + 1..y).for_each(|y| {
            flowing_water.insert((x, y));
        });

        overflows
    }

    enum FlowEnd {
        /// Stopped by a wall beyond pos X.
        ///
        /// ```text
        /// +------------+------------+
        /// | Left end   |  Right end |
        /// +------------+------------+
        /// | #X~~~~     |     ~~~~X# |
        /// | ###### ... | ... ###### |
        /// +------------+------------+
        /// ```
        BeforeWall(Pos),

        /// Overflowing at pos X.
        ///
        /// ```text
        /// +------------+------------+
        /// | Left end   |  Right end |
        /// +------------+------------+
        /// | X~~~~~     |     ~~~~~X |
        /// | |##### ... | ... #####| |
        /// +------------+------------+
        /// ```
        Overflow(Pos),
    }

    fn find_left_end(from: Pos, clay: &HashSet<Pos>, pooled_water: &mut HashSet<Pos>) -> FlowEnd {
        let (x, y) = from;

        match (
            clay.contains(&(x - 1, y)),
            clay.contains(&(x - 1, y + 1)) || pooled_water.contains(&(x - 1, y + 1)),
        ) {
            (true, _) => FlowEnd::BeforeWall((x, y)),
            (false, false) => FlowEnd::Overflow((x - 1, y)),
            (false, true) => find_left_end((x - 1, y), clay, pooled_water),
        }
    }

    fn find_right_end(from: Pos, clay: &HashSet<Pos>, pooled_water: &mut HashSet<Pos>) -> FlowEnd {
        let (x, y) = from;

        match (
            clay.contains(&(x + 1, y)),
            clay.contains(&(x + 1, y + 1)) || pooled_water.contains(&(x + 1, y + 1)),
        ) {
            (true, _) => FlowEnd::BeforeWall((x, y)),
            (false, false) => FlowEnd::Overflow((x + 1, y)),
            (false, true) => find_right_end((x + 1, y), clay, pooled_water),
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"x=495, y=2..7
y=7, x=495..501
x=501, y=3..7
x=498, y=2..4
x=506, y=1..2
x=498, y=10..13
x=504, y=10..13
y=13, x=498..504";

            assert_eq!(part_1(input).unwrap(), 57);
        }

        #[test]
        fn example_2() {
            let input = r"x=495, y=2..7
y=7, x=495..501
x=501, y=3..7
x=498, y=2..4
x=506, y=1..2
x=498, y=10..13
x=504, y=10..13
y=13, x=498..504";

            assert_eq!(part_2(input).unwrap(), 29);
        }
    }
}
