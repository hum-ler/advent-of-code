use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<String> {
        // See https://en.wikipedia.org/wiki/Summed-area_table.

        let max_power_3x3 = max_power_3x3(input.parse()?)?;

        Ok(format!("{},{}", max_power_3x3.0, max_power_3x3.1))
    }

    pub(super) fn part_2(input: &str) -> Result<String> {
        let (pos, size) = max_power(input.parse()?)?;

        Ok(format!("{},{},{}", pos.0, pos.1, size))
    }

    /// (x, y)
    type Pos = (usize, usize);

    /// Finds the top-left [Pos] of a 3x3 grid with the max power.
    fn max_power_3x3(grid_serial_number: i32) -> Result<Pos> {
        let grid = (0..=300)
            .map(|y| {
                (0..=300)
                    .map(|x| {
                        if x == 0 || y == 0 {
                            0
                        } else {
                            power_level(x, y, grid_serial_number)
                        }
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();

        let mut table = [[0; 301]; 301];
        for y in 1..=300 {
            for x in 1..=300 {
                table[y][x] = grid[y][x] + table[y - 1][x] + table[y][x - 1] - table[y - 1][x - 1];
            }
        }

        (1..=298)
            .flat_map(|y| {
                (1..=298)
                    .map({
                        |x| {
                            (
                                (x, y),
                                table[y - 1][x - 1] + table[y + 2][x + 2]
                                    - table[y - 1][x + 2]
                                    - table[y + 2][x - 1],
                            )
                        }
                    })
                    .collect::<Vec<_>>() // avoid moving table array
            })
            .max_by_key(|t| t.1)
            .map(|t| t.0)
            .ok_or(anyhow!("Cannot find max power"))
    }

    /// Finds the top-left [Pos] of a square grid with the max power.
    ///
    /// Returns the top-left corner [Pos] and the size of the square grid.
    fn max_power(grid_serial_number: i32) -> Result<(Pos, usize)> {
        let grid = (0..=300)
            .map(|y| {
                (0..=300)
                    .map(|x| {
                        if x == 0 || y == 0 {
                            0
                        } else {
                            power_level(x, y, grid_serial_number)
                        }
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();

        let mut table = [[0; 301]; 301];
        for y in 1..=300 {
            for x in 1..=300 {
                table[y][x] = grid[y][x] + table[y - 1][x] + table[y][x - 1] - table[y - 1][x - 1];
            }
        }

        (1..=300)
            .flat_map(|size| {
                (1..=(301 - size))
                    .flat_map(|y| {
                        (1..=(301 - size))
                            .map({
                                |x| {
                                    (
                                        (x, y),
                                        size,
                                        table[y - 1][x - 1] + table[y + size - 1][x + size - 1]
                                            - table[y - 1][x + size - 1]
                                            - table[y + size - 1][x - 1],
                                    )
                                }
                            })
                            .collect::<Vec<_>>() // avoid moving table array
                    })
                    .collect::<Vec<_>>() // avoid moving table array
            })
            .max_by_key(|t| t.2)
            .map(|t| (t.0, t.1))
            .ok_or(anyhow!("Cannot find max power"))
    }

    fn power_level(x: i32, y: i32, grid_serial_number: i32) -> i32 {
        let rack_id = x + 10;

        let mut power_level = rack_id * y;
        power_level += grid_serial_number;
        power_level *= rack_id;
        power_level %= 1000;
        power_level /= 100;
        power_level -= 5;

        power_level
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(max_power_3x3(18).unwrap(), (33, 45));
            assert_eq!(max_power_3x3(42).unwrap(), (21, 61));
        }

        #[test]
        fn test_1() {
            assert_eq!(power_level(3, 5, 8), 4);
            assert_eq!(power_level(122, 79, 57), -5);
            assert_eq!(power_level(217, 196, 39), 0);
            assert_eq!(power_level(101, 153, 71), 4);
        }

        #[test]
        fn example_2() {
            assert_eq!(max_power(18).unwrap(), ((90, 269), 16));
            assert_eq!(max_power(42).unwrap(), ((232, 251), 12));
        }
    }
}
