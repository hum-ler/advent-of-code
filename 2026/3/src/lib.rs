use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let map = input.parse::<Map>()?;

        Ok(count_simple_squares(&map))
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let map = input.parse::<Map>()?;

        Ok(count_rotated_squares(&map))
    }

    struct Map {
        trees: Vec<Vec<bool>>,
        size: usize,
    }

    impl std::str::FromStr for Map {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let trees = s
                .lines()
                .map(|line| {
                    line.chars()
                        .map(|ch| match ch {
                            '.' => Ok(false),
                            '#' => Ok(true),
                            _ => Err(anyhow!("Invalid input: {}", ch)),
                        })
                        .collect::<Result<Vec<_>>>()
                })
                .collect::<Result<Vec<_>>>()?;

            let size = trees.len();
            if !trees.iter().all(|row| row.len() == size) {
                bail!("Input is not square");
            }

            Ok(Self { trees, size })
        }
    }

    /// (row, col)
    type Pos = (usize, usize);

    fn count_simple_squares(map: &Map) -> u32 {
        let mut squares = 0;

        for size in 1..=map.size {
            for row in 0..map.size - size {
                for col in 0..map.size - size {
                    if is_simple_square((row, col), size, &map.trees) {
                        squares += 1;
                    }
                }
            }
        }

        squares
    }

    fn is_simple_square(top_left: Pos, size: usize, trees: &[Vec<bool>]) -> bool {
        let (row, col) = top_left;

        // Panics if OOB.
        trees[row][col] // top left
            && trees[row][col + size] // top right
            && trees[row + size][col + size] // bottom right
            && trees[row + size][col] // bottom left
    }

    fn count_rotated_squares(map: &Map) -> u32 {
        let mut squares = 0;

        for size in 1..=map.size {
            for row in 0..map.size - size {
                for col in 0..map.size - size {
                    squares += count_rotated_squares_at_pos((row, col), size, &map.trees);
                }
            }
        }

        squares
    }

    fn count_rotated_squares_at_pos(top_left: Pos, size: usize, trees: &[Vec<bool>]) -> u32 {
        let (row, col) = top_left;

        let mut squares = 0;

        for offset in 0..size {
            // If offset goes up to size, that would be a 90° rotation and a double-count.

            // Panics if OOB.
            if trees[row][col + offset]
                && trees[row + offset][col + size]
                && trees[row + size][col + size - offset]
                && trees[row + size - offset][col]
            {
                squares += 1;
            }
        }

        squares
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1_a() {
            let input = "#...#
.....
.....
.....
#...#";

            assert_eq!(part_1(input).unwrap(), 1);
        }

        #[test]
        fn example_1_b() {
            let input = ".#..#
.....
.....
.#..#
.....";

            assert_eq!(part_1(input).unwrap(), 1);
        }

        #[test]
        fn example_1_c() {
            let input = ".....
.....
.##..
.##..
.....";

            assert_eq!(part_1(input).unwrap(), 1);
        }

        #[test]
        fn example_1_d() {
            let input = "#.###
.##.#
##.##
.#.#.
.##.#";

            assert_eq!(part_1(input).unwrap(), 1);
        }

        #[test]
        fn example_1_e() {
            let input = "#..#
.##.
.##.
#..#";

            assert_eq!(part_1(input).unwrap(), 2);
        }

        #[test]
        fn example_1_f() {
            let input = "#...#
.....
..#.#
.....
#.#.#";

            assert_eq!(part_1(input).unwrap(), 2);
        }

        #[test]
        fn example_1_g() {
            let input = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";

            assert_eq!(part_1(input).unwrap(), 2);
        }

        #[test]
        fn example_1_h() {
            let input = ".##..
.##.#
.....
#.##.
..##.";

            assert_eq!(part_1(input).unwrap(), 2);
        }

        #[test]
        fn example_1_i() {
            let input = "#.#.#
.....
#.#.#
.....
#.#.#";

            assert_eq!(part_1(input).unwrap(), 5);
        }

        #[test]
        fn example_1_j() {
            let input = "#####
#####
#####
#####
#####";

            assert_eq!(part_1(input).unwrap(), 30);
        }

        #[test]
        fn example_2_a() {
            let input = "#...#
.....
.....
.....
#...#";

            assert_eq!(part_2(input).unwrap(), 1);
        }

        #[test]
        fn example_2_b() {
            let input = ".#...
....#
.....
#....
...#.";

            assert_eq!(part_2(input).unwrap(), 1);
        }

        #[test]
        fn example_2_c() {
            let input = "..#..
.....
#...#
.....
..#..";

            assert_eq!(part_2(input).unwrap(), 1);
        }

        #[test]
        fn example_2_d() {
            let input = "....#..
.......
#......
.......
......#
.......
..#....";

            assert_eq!(part_2(input).unwrap(), 1);
        }

        #[test]
        fn example_2_e() {
            let input = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";

            assert_eq!(part_2(input).unwrap(), 6);
        }

        #[test]
        fn example_2_f() {
            let input = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

            assert_eq!(part_2(input).unwrap(), 6);
        }

        #[test]
        fn example_2_g() {
            let input = "#.###
.##.#
##.##
.#.#.
.##.#";

            assert_eq!(part_2(input).unwrap(), 5);
        }

        #[test]
        fn example_2_h() {
            let input = "#######
#######
#######
#######
#######
#######
#######";

            assert_eq!(part_2(input).unwrap(), 196);
        }
    }
}
