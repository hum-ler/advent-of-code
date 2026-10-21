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
        let seats = parse_input_into_seats(input)?;

        let seats = simulate_until_stable(seats, 4, count_surrounding_occupied_neighbours);

        Ok(seats
            .into_iter()
            .flatten()
            .filter(|seat| *seat == Seat::Occupied)
            .count())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let seats = parse_input_into_seats(input)?;

        let seats = simulate_until_stable(seats, 5, count_surrounding_visible_occupied_seats);

        Ok(seats
            .into_iter()
            .flatten()
            .filter(|seat| *seat == Seat::Occupied)
            .count())
    }

    #[derive(Clone, Copy, PartialEq)]
    enum Seat {
        Floor,
        Empty,
        Occupied,
    }

    fn parse_input_into_seats(input: &str) -> Result<Vec<Vec<Seat>>> {
        input
            .lines()
            .map(|line| {
                line.chars()
                    .map(|ch| match ch {
                        '.' => Ok(Seat::Floor),
                        'L' => Ok(Seat::Empty),
                        _ => Err(anyhow!("Invalid seat: {}", ch)),
                    })
                    .collect::<Result<Vec<_>>>()
            })
            .collect()
    }

    /// Simulates waiting area seating until it stabilises.
    ///
    /// tolerance is the min num of occupied seats surrounding an occupied seat that will cause it
    /// to become empty.
    ///
    /// count_surrounding_occupied_seats is a fn that takes (row, col, total_rows, total_cols,
    /// seats) as args and returns the num of occupied seats surrounding the pos (row, col).
    fn simulate_until_stable<T>(
        mut seats: Vec<Vec<Seat>>,
        tolerance: u8,
        count_surrounding_occupied_seats: T,
    ) -> Vec<Vec<Seat>>
    where
        T: Fn(usize, usize, usize, usize, &[Vec<Seat>]) -> u8,
    {
        let rows = seats.len();
        let cols = seats.first().map_or(0, Vec::len);

        let mut snapshot = vec![vec![Seat::Floor; cols]; rows];
        while seats != snapshot {
            snapshot = seats.clone();

            (0..rows).for_each(|row| {
                (0..cols).for_each(|col| {
                    match (
                        snapshot[row][col],
                        count_surrounding_occupied_seats(row, col, rows, cols, &snapshot),
                    ) {
                        (Seat::Empty, 0) => seats[row][col] = Seat::Occupied,
                        (Seat::Occupied, surrounding_occupied_seats)
                            if surrounding_occupied_seats >= tolerance =>
                        {
                            seats[row][col] = Seat::Empty;
                        }
                        _ => {}
                    }
                });
            });
        }

        seats
    }

    fn count_surrounding_occupied_neighbours(
        row: usize,
        col: usize,
        rows: usize,
        cols: usize,
        seats: &[Vec<Seat>],
    ) -> u8 {
        let mut occupied_neighbours = 0;

        if row > 0 && seats[row - 1][col] == Seat::Occupied {
            occupied_neighbours += 1;
        }
        if row > 0 && col < cols - 1 && seats[row - 1][col + 1] == Seat::Occupied {
            occupied_neighbours += 1;
        }
        if col < cols - 1 && seats[row][col + 1] == Seat::Occupied {
            occupied_neighbours += 1;
        }
        if row < rows - 1 && col < cols - 1 && seats[row + 1][col + 1] == Seat::Occupied {
            occupied_neighbours += 1;
        }
        if row < rows - 1 && seats[row + 1][col] == Seat::Occupied {
            occupied_neighbours += 1;
        }
        if row < rows - 1 && col > 0 && seats[row + 1][col - 1] == Seat::Occupied {
            occupied_neighbours += 1;
        }
        if col > 0 && seats[row][col - 1] == Seat::Occupied {
            occupied_neighbours += 1;
        }
        if row > 0 && col > 0 && seats[row - 1][col - 1] == Seat::Occupied {
            occupied_neighbours += 1;
        }

        occupied_neighbours
    }

    fn count_surrounding_visible_occupied_seats(
        row: usize,
        col: usize,
        rows: usize,
        cols: usize,
        seats: &[Vec<Seat>],
    ) -> u8 {
        let mut visible_occupied_seats = 0;

        {
            let mut row = row;

            while row > 0 {
                match seats[row - 1][col] {
                    Seat::Floor => row -= 1,
                    Seat::Empty => break,
                    Seat::Occupied => {
                        visible_occupied_seats += 1;

                        break;
                    }
                }
            }
        }
        {
            let mut row = row;
            let mut col = col;

            while row > 0 && col < cols - 1 {
                match seats[row - 1][col + 1] {
                    Seat::Floor => {
                        row -= 1;
                        col += 1;
                    }
                    Seat::Empty => break,
                    Seat::Occupied => {
                        visible_occupied_seats += 1;

                        break;
                    }
                }
            }
        }
        {
            let mut col = col;

            while col < cols - 1 {
                match seats[row][col + 1] {
                    Seat::Floor => col += 1,
                    Seat::Empty => break,
                    Seat::Occupied => {
                        visible_occupied_seats += 1;

                        break;
                    }
                }
            }
        }
        {
            let mut row = row;
            let mut col = col;

            while row < rows - 1 && col < cols - 1 {
                match seats[row + 1][col + 1] {
                    Seat::Floor => {
                        row += 1;
                        col += 1;
                    }
                    Seat::Empty => break,
                    Seat::Occupied => {
                        visible_occupied_seats += 1;

                        break;
                    }
                }
            }
        }
        {
            let mut row = row;

            while row < rows - 1 {
                match seats[row + 1][col] {
                    Seat::Floor => row += 1,
                    Seat::Empty => break,
                    Seat::Occupied => {
                        visible_occupied_seats += 1;

                        break;
                    }
                }
            }
        }
        {
            let mut row = row;
            let mut col = col;

            while row < rows - 1 && col > 0 {
                match seats[row + 1][col - 1] {
                    Seat::Floor => {
                        row += 1;
                        col -= 1;
                    }
                    Seat::Empty => break,
                    Seat::Occupied => {
                        visible_occupied_seats += 1;

                        break;
                    }
                }
            }
        }
        {
            let mut col = col;

            while col > 0 {
                match seats[row][col - 1] {
                    Seat::Floor => col -= 1,
                    Seat::Empty => break,
                    Seat::Occupied => {
                        visible_occupied_seats += 1;

                        break;
                    }
                }
            }
        }
        {
            let mut row = row;
            let mut col = col;

            while row > 0 && col > 0 {
                match seats[row - 1][col - 1] {
                    Seat::Floor => {
                        row -= 1;
                        col -= 1;
                    }
                    Seat::Empty => break,
                    Seat::Occupied => {
                        visible_occupied_seats += 1;

                        break;
                    }
                }
            }
        }

        visible_occupied_seats
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"L.LL.LL.LL
LLLLLLL.LL
L.L.L..L..
LLLL.LL.LL
L.LL.LL.LL
L.LLLLL.LL
..L.L.....
LLLLLLLLLL
L.LLLLLL.L
L.LLLLL.LL";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 37);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 26);
        }
    }
}
