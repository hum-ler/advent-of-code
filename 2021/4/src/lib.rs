use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::str::FromStr;

    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let (drawn_nums, bingo_boards) = parse_input_into_nums_and_boards(input)?;

        first_winning_score(&drawn_nums, &bingo_boards)
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let (drawn_nums, bingo_boards) = parse_input_into_nums_and_boards(input)?;

        last_winning_score(&drawn_nums, &bingo_boards)
    }

    struct BingoBoard {
        nums: [u8; 25],
    }

    impl FromStr for BingoBoard {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let nums = s
                .split_whitespace()
                .map(str::parse)
                .collect::<Result<Vec<_>, _>>()?;
            let nums = nums
                .try_into()
                .map_err(|nums| anyhow!("Cannot map Vec to array: {:?}", nums))?;

            Ok(Self { nums })
        }
    }

    impl BingoBoard {
        /// Gets the [BingoBoard] nums as row Vecs.
        fn rows_of_refs(&self) -> Vec<Vec<&u8>> {
            vec![
                vec![
                    &self.nums[0],
                    &self.nums[1],
                    &self.nums[2],
                    &self.nums[3],
                    &self.nums[4],
                ],
                vec![
                    &self.nums[5],
                    &self.nums[6],
                    &self.nums[7],
                    &self.nums[8],
                    &self.nums[9],
                ],
                vec![
                    &self.nums[10],
                    &self.nums[11],
                    &self.nums[12],
                    &self.nums[13],
                    &self.nums[14],
                ],
                vec![
                    &self.nums[15],
                    &self.nums[16],
                    &self.nums[17],
                    &self.nums[18],
                    &self.nums[19],
                ],
                vec![
                    &self.nums[20],
                    &self.nums[21],
                    &self.nums[22],
                    &self.nums[23],
                    &self.nums[24],
                ],
            ]
        }

        /// Gets the [BingoBoard] nums as col Vecs.
        fn cols_of_refs(&self) -> Vec<Vec<&u8>> {
            vec![
                vec![
                    &self.nums[0],
                    &self.nums[5],
                    &self.nums[10],
                    &self.nums[15],
                    &self.nums[20],
                ],
                vec![
                    &self.nums[1],
                    &self.nums[6],
                    &self.nums[11],
                    &self.nums[16],
                    &self.nums[21],
                ],
                vec![
                    &self.nums[2],
                    &self.nums[7],
                    &self.nums[12],
                    &self.nums[17],
                    &self.nums[22],
                ],
                vec![
                    &self.nums[3],
                    &self.nums[8],
                    &self.nums[13],
                    &self.nums[18],
                    &self.nums[23],
                ],
                vec![
                    &self.nums[4],
                    &self.nums[9],
                    &self.nums[14],
                    &self.nums[19],
                    &self.nums[24],
                ],
            ]
        }

        /// Find the index of num in drawn_nums that results in the [BingoBoard] winning.
        fn win_after(&self, drawn_nums: &[u8]) -> Option<usize> {
            let mut rows = self.rows_of_refs();
            let mut cols = self.cols_of_refs();

            for (index, drawn_num) in drawn_nums.iter().enumerate() {
                for row in rows.iter_mut() {
                    row.iter()
                        .position(|&board_num| board_num == drawn_num)
                        .map(|pos| row.swap_remove(pos));

                    if row.is_empty() {
                        return Some(index);
                    }
                }

                for col in cols.iter_mut() {
                    col.iter()
                        .position(|&board_num| board_num == drawn_num)
                        .map(|pos| col.swap_remove(pos));

                    if col.is_empty() {
                        return Some(index);
                    }
                }
            }

            None
        }
    }

    fn parse_input_into_nums_and_boards(input: &str) -> Result<(Vec<u8>, Vec<BingoBoard>)> {
        let Some((nums, boards)) = input.split_once("\n\n") else {
            bail!("Cannot split input into nums and boards: {}", input);
        };

        let nums = nums
            .split_terminator(',')
            .map(str::parse)
            .collect::<Result<Vec<_>, _>>()?;

        let boards = boards
            .split_terminator("\n\n")
            .map(str::parse)
            .collect::<Result<Vec<_>>>()?;

        Ok((nums, boards))
    }

    /// Calculates the final score of the first winning [BingoBoard].
    fn first_winning_score(drawn_nums: &[u8], boards: &[BingoBoard]) -> Result<u32> {
        let Some((winning_nums, drawn_nums_pos)) = boards
            .iter()
            .filter_map(|board| board.win_after(drawn_nums).map(|pos| (board.nums, pos)))
            .min_by_key(|t| t.1)
        else {
            bail!("Cannot find winning nums");
        };

        let Some(&called_num) = drawn_nums.get(drawn_nums_pos) else {
            bail!("Cannot extract called drawn num");
        };

        Ok((called_num as u32)
            * winning_nums
                .into_iter()
                .filter(|num| !&drawn_nums[..=drawn_nums_pos].contains(num))
                .map(|num| num as u32)
                .sum::<u32>())
    }

    /// Calculates the final score of the last winning [BingoBoard].
    fn last_winning_score(drawn_nums: &[u8], boards: &[BingoBoard]) -> Result<u32> {
        let Some((winning_nums, drawn_nums_pos)) = boards
            .iter()
            .filter_map(|board| board.win_after(drawn_nums).map(|pos| (board.nums, pos)))
            .max_by_key(|t| t.1)
        else {
            bail!("Cannot find winning nums");
        };

        let Some(&called_num) = drawn_nums.get(drawn_nums_pos) else {
            bail!("Cannot extract called drawn num");
        };

        Ok((called_num as u32)
            * winning_nums
                .into_iter()
                .filter(|num| !&drawn_nums[..=drawn_nums_pos].contains(num))
                .map(|num| num as u32)
                .sum::<u32>())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"7,4,9,5,11,17,23,2,0,14,21,24,10,16,13,6,15,25,12,22,18,20,8,19,3,26,1

22 13 17 11  0
8  2 23  4 24
21  9 14 16  7
6 10  3 18  5
1 12 20 15 19

3 15  0  2 22
9 18 13 17  5
19  8  7 25 23
20 11 10 24  4
14 21 16 12  6

14 21 17 24  4
10 16 15  9 19
18  8 23 26 20
22 11 13  6  5
2  0 12  3  7";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 4512);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 1924);
        }
    }
}
