use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::HashMap;

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        // 37 36 35 34 33 32 31
        // 38 17 16 15 14 13 30
        // 39 18  5  4  3 12 29
        // 40 19  6  1  2 11 28
        // 41 20  7  8  9 10 27
        // 42 21 22 23 24 25 26
        // 43 44 45 46 47 48 49 ...
        //
        //    Let (0, 0) = pos(1)
        // =>     (n, n) = pos((2n + 1)^2)
        //
        // Each square n has   (2n + 1)^2 - (2n - 1)^2            elements
        //                   = (2n + 1 + 2n - 1)(2n + 1 - 2n + 1) elements
        //                   = 8n                                 elements

        let index = input.parse::<u32>()?;

        let Some(pos) = pos(index) else {
            return Err(anyhow!("Cannot find pos of index: {}", index));
        };

        Ok(manhanttan_distance(pos))
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let input = input.parse::<u32>()?;

        Ok(first_value_larger_than(input))
    }

    /// (x, y)
    type Pos = (i32, i32);

    /// Gets the [Pos] of the given index.
    fn pos(index: u32) -> Option<Pos> {
        if index == 0 {
            return None;
        }

        if index == 1 {
            return Some((0, 0));
        }

        // Work in i32.
        let index = index as i32;

        // Find out which square the index belongs to.
        let mut n = 2i32;
        let mut bottom_right;
        loop {
            bottom_right = (2 * n + 1).pow(2);
            if bottom_right >= index {
                break;
            }

            n += 1;
        }

        // Figure out which quarter the index belongs to, and calculate the pos.
        let offset = bottom_right - index;
        let quarter = 2 * n;
        if (0..quarter).contains(&offset) {
            // Bottom
            Some((-n + offset % quarter, n))
        } else if (quarter..2 * quarter).contains(&offset) {
            // Left
            Some((-n, -n + offset % quarter))
        } else if (2 * quarter..3 * quarter).contains(&offset) {
            // Top
            Some((n - offset % quarter, -n))
        } else if (3 * quarter..4 * quarter).contains(&offset) {
            // Right
            Some((n, n - offset % quarter))
        } else {
            None
        }
    }

    fn manhanttan_distance(pos: Pos) -> u32 {
        pos.0.unsigned_abs() + pos.1.unsigned_abs()
    }

    enum SpiralDirection {
        Up,
        Left,
        Down,
        Right,
    }

    /// Generates the spiral and returns the first value that is larger than the given input.
    fn first_value_larger_than(input: u32) -> u32 {
        // Init by making n = 0 complete.
        let mut values: HashMap<Pos, u32> = HashMap::from([((0, 0), 1)]);
        let mut n = 0;
        let mut direction = SpiralDirection::Right;
        let mut pos = (0, 0);
        loop {
            n += 1;
            pos = (pos.0 + 1, pos.1 + 1); // nudge pos into the next square

            // 4 sides per square.
            for _ in 0..4 {
                direction = match direction {
                    SpiralDirection::Up => SpiralDirection::Left,
                    SpiralDirection::Left => SpiralDirection::Down,
                    SpiralDirection::Down => SpiralDirection::Right,
                    SpiralDirection::Right => SpiralDirection::Up,
                };

                // 2n elements per side.
                for _ in 0..2 * n {
                    pos = match direction {
                        SpiralDirection::Up => (pos.0, pos.1 - 1),
                        SpiralDirection::Left => (pos.0 - 1, pos.1),
                        SpiralDirection::Down => (pos.0, pos.1 + 1),
                        SpiralDirection::Right => (pos.0 + 1, pos.1),
                    };

                    let value = [
                        (pos.0, pos.1 - 1),
                        (pos.0 + 1, pos.1 - 1),
                        (pos.0 + 1, pos.1),
                        (pos.0 + 1, pos.1 + 1),
                        (pos.0, pos.1 + 1),
                        (pos.0 - 1, pos.1 + 1),
                        (pos.0 - 1, pos.1),
                        (pos.0 - 1, pos.1 - 1),
                    ]
                    .iter()
                    .filter_map(|pos| values.get(pos))
                    .sum::<u32>();

                    if value > input {
                        return value;
                    }

                    values.entry(pos).or_insert(value);
                }
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("1").unwrap(), 0);
            assert_eq!(part_1("12").unwrap(), 3);
            assert_eq!(part_1("23").unwrap(), 2);
            assert_eq!(part_1("1024").unwrap(), 31);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2("800").unwrap(), 806);
        }
    }
}
