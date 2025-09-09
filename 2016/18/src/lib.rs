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

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let row = input
            .chars()
            .map(|ch| match ch {
                '^' => Ok(true),
                '.' => Ok(false),
                _ => Err(anyhow!("Invalid tile: {}", ch)),
            })
            .collect::<Result<Vec<_>>>()?;

        Ok(generate_room(&row, 40)
            .into_iter()
            .flatten()
            .filter(|&tile| !tile)
            .count())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        // 400000 rows of 100 bools does not consume that much memory (40M).

        let row = input
            .chars()
            .map(|ch| match ch {
                '^' => Ok(true),
                '.' => Ok(false),
                _ => Err(anyhow!("Invalid tile: {}", ch)),
            })
            .collect::<Result<Vec<_>>>()?;

        Ok(generate_room(&row, 400000)
            .into_iter()
            .flatten()
            .filter(|&tile| !tile)
            .count())
    }

    /// Generates the entire room.
    ///
    /// rows includes the init row.
    fn generate_room(init: &[bool], rows: usize) -> Vec<Vec<bool>> {
        let mut room = vec![Vec::from(init)];

        for prev_row in 0..rows - 1 {
            room.push(generate_row(&room[prev_row]));
        }

        room
    }

    fn generate_row(prev_row: &[bool]) -> Vec<bool> {
        let mut snapshot = vec![false];
        snapshot.extend_from_slice(prev_row);
        snapshot.push(false);

        snapshot
            .windows(3)
            .map(|window| {
                matches!(
                    window,
                    [true, true, false]
                        | [false, true, true]
                        | [true, false, false]
                        | [false, false, true]
                )
            })
            .collect()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(
                generate_room(&[false, false, true, true, false], 3),
                [
                    [false, false, true, true, false],
                    [false, true, true, true, true],
                    [true, true, false, false, true],
                ]
            );

            let room = generate_room(
                &[
                    false, true, true, false, true, false, true, true, true, true,
                ],
                10,
            );
            let safe_count = room.into_iter().flatten().filter(|&tile| !tile).count();
            assert_eq!(safe_count, 38);
        }
    }
}
