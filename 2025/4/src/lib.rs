use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::HashSet;

    use anyhow::Result;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let rolls = parse_input_into_rolls(input);

        Ok(accessible_rolls(&rolls).len())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let mut rolls = parse_input_into_rolls(input);

        let mut removed_rolls = 0;

        while let accessible_rolls = accessible_rolls(&rolls)
            && !accessible_rolls.is_empty()
        {
            removed_rolls += accessible_rolls.len();
            rolls.retain(|roll| !accessible_rolls.contains(roll));
        }

        Ok(removed_rolls)
    }

    /// (row, col)
    ///
    /// Uses signed type to avoid the < 0 check required for usize.
    type Pos = (i32, i32);

    fn parse_input_into_rolls(input: &str) -> HashSet<Pos> {
        input
            .lines()
            .enumerate()
            .flat_map(|(row, line)| {
                line.char_indices()
                    .filter_map(move |(col, ch)| (ch == '@').then_some((row as i32, col as i32)))
            })
            .collect()
    }

    fn accessible_rolls(rolls: &HashSet<Pos>) -> HashSet<Pos> {
        rolls
            .iter()
            .filter(|&&(row, col)| {
                [
                    (row - 1, col),
                    (row - 1, col + 1),
                    (row, col + 1),
                    (row + 1, col + 1),
                    (row + 1, col),
                    (row + 1, col - 1),
                    (row, col - 1),
                    (row - 1, col - 1),
                ]
                .into_iter()
                .filter(|pos| rolls.contains(pos))
                .count()
                    < 4
            })
            .copied()
            .collect()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 13);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 43);
        }
    }
}
