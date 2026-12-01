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

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let mut map = parse_input_into_map(input)?;

        deduce_tiles(&mut map);

        Ok(map_print_time(&map))
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let mut map = parse_input_into_map(input)?;

        deduce_tiles(&mut map);

        deduce_circuit(&mut map)?;

        Ok(map_print_time(&map))
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Tile {
        Obstruction,
        Damaged,
        Vertical,
        Horizontal,
        CornerF,
        Corner7,
        CornerL,
        CornerJ,
    }

    impl TryFrom<char> for Tile {
        type Error = anyhow::Error;

        fn try_from(value: char) -> std::result::Result<Self, Self::Error> {
            match value {
                '#' => Ok(Self::Obstruction),
                '.' => Ok(Self::Damaged),
                '|' => Ok(Self::Vertical),
                '-' => Ok(Self::Horizontal),
                'F' => Ok(Self::CornerF),
                '7' => Ok(Self::Corner7),
                'L' => Ok(Self::CornerL),
                'J' => Ok(Self::CornerJ),
                _ => Err(anyhow!("Invalid tile: {}", value)),
            }
        }
    }

    fn parse_input_into_map(input: &str) -> Result<Vec<Vec<Tile>>> {
        let map = input
            .lines()
            .map(|line| line.chars().map(Tile::try_from).collect::<Result<Vec<_>>>())
            .collect::<Result<Vec<_>>>()?;

        if !map.iter().all(|line| line.len() == map.len()) {
            bail!("Input is not square");
        }

        Ok(map)
    }

    /// (row, col)
    type Pos = (usize, usize);

    /// Replaces the [Tile::Damaged]s inside `map` where the correct [Tile] is certain.
    fn deduce_tiles(map: &mut [Vec<Tile>]) {
        loop {
            let snapshot = map.to_owned();

            map.iter_mut().enumerate().for_each(|(row, tiles)| {
                tiles.iter_mut().enumerate().for_each(|(col, tile)| {
                    if !matches!(tile, Tile::Damaged) {
                        return;
                    }

                    let pos = (row, col);

                    match (
                        has_top_block(pos, &snapshot),
                        has_right_block(pos, &snapshot),
                        has_bottom_block(pos, &snapshot),
                        has_left_block(pos, &snapshot),
                    ) {
                        (true, true, false, false) => {
                            *tile = Tile::Corner7;
                            return;
                        }
                        (false, true, true, false) => {
                            *tile = Tile::CornerJ;
                            return;
                        }
                        (false, false, true, true) => {
                            *tile = Tile::CornerL;
                            return;
                        }
                        (true, false, false, true) => {
                            *tile = Tile::CornerF;
                            return;
                        }
                        (true, false, true, false) => {
                            *tile = Tile::Horizontal;
                            return;
                        }
                        (false, true, false, true) => {
                            *tile = Tile::Vertical;
                            return;
                        }
                        _ => {}
                    }

                    match (
                        has_top_connection(pos, &snapshot),
                        has_right_connection(pos, &snapshot),
                        has_bottom_connection(pos, &snapshot),
                        has_left_connection(pos, &snapshot),
                    ) {
                        (true, true, false, false) => *tile = Tile::CornerL,
                        (false, true, true, false) => *tile = Tile::CornerF,
                        (false, false, true, true) => *tile = Tile::Corner7,
                        (true, false, false, true) => *tile = Tile::CornerJ,
                        (true, false, true, false) => *tile = Tile::Vertical,
                        (false, true, false, true) => *tile = Tile::Horizontal,
                        _ => {}
                    }
                });
            });

            if snapshot == map {
                break;
            }
        }
    }

    /// Checks whether the [Tile] *above* `pos` cannot make a connection to `pos`.
    fn has_top_block(pos: Pos, map: &[Vec<Tile>]) -> bool {
        let (row, col) = pos;

        if let Some(tile) = row
            .checked_sub(1)
            .and_then(|row| map.get(row))
            .and_then(|tiles| tiles.get(col))
        {
            matches!(
                tile,
                Tile::Obstruction | Tile::Horizontal | Tile::CornerL | Tile::CornerJ
            )
        } else {
            true
        }
    }

    /// Checks whether the [Tile] *above* `pos` must make a connection to `pos`.
    fn has_top_connection(pos: Pos, map: &[Vec<Tile>]) -> bool {
        let (row, col) = pos;

        if let Some(tile) = row
            .checked_sub(1)
            .and_then(|row| map.get(row))
            .and_then(|tiles| tiles.get(col))
        {
            matches!(tile, Tile::Vertical | Tile::CornerF | Tile::Corner7)
        } else {
            false
        }
    }

    /// Checks whether the [Tile] *to the right of* `pos` cannot make a connection to `pos`.
    fn has_right_block(pos: Pos, map: &[Vec<Tile>]) -> bool {
        let (row, col) = pos;

        if let Some(tile) = col
            .checked_add(1)
            .and_then(|col| map.get(row).and_then(|tiles| tiles.get(col)))
        {
            matches!(
                tile,
                Tile::Obstruction | Tile::Vertical | Tile::CornerF | Tile::CornerL
            )
        } else {
            true
        }
    }

    /// Checks whether the [Tile] *to the right of* `pos` must make a connection to `pos`.
    fn has_right_connection(pos: Pos, map: &[Vec<Tile>]) -> bool {
        let (row, col) = pos;

        if let Some(tile) = col
            .checked_add(1)
            .and_then(|col| map.get(row).and_then(|tiles| tiles.get(col)))
        {
            matches!(tile, Tile::Horizontal | Tile::Corner7 | Tile::CornerJ)
        } else {
            false
        }
    }

    /// Checks whether the [Tile] *below* `pos` cannot make a connection to `pos`.
    fn has_bottom_block(pos: Pos, map: &[Vec<Tile>]) -> bool {
        let (row, col) = pos;

        if let Some(tile) = row
            .checked_add(1)
            .and_then(|row| map.get(row))
            .and_then(|tiles| tiles.get(col))
        {
            matches!(
                tile,
                Tile::Obstruction | Tile::Horizontal | Tile::CornerF | Tile::Corner7
            )
        } else {
            true
        }
    }

    /// Checks whether the [Tile] *below* `pos` must make a connection to `pos`.
    fn has_bottom_connection(pos: Pos, map: &[Vec<Tile>]) -> bool {
        let (row, col) = pos;

        if let Some(tile) = row
            .checked_add(1)
            .and_then(|row| map.get(row))
            .and_then(|tiles| tiles.get(col))
        {
            matches!(tile, Tile::Vertical | Tile::CornerL | Tile::CornerJ)
        } else {
            false
        }
    }

    /// Checks whether the [Tile] *to the left of* `pos` cannot make a connection to `pos`.
    fn has_left_block(pos: Pos, map: &[Vec<Tile>]) -> bool {
        let (row, col) = pos;

        if let Some(tile) = col
            .checked_sub(1)
            .and_then(|col| map.get(row).and_then(|tiles| tiles.get(col)))
        {
            matches!(
                tile,
                Tile::Obstruction | Tile::Vertical | Tile::Corner7 | Tile::CornerJ
            )
        } else {
            true
        }
    }

    /// Checks whether the [Tile] *to the left of* `pos` must make a connection to `pos`.
    fn has_left_connection(pos: Pos, map: &[Vec<Tile>]) -> bool {
        let (row, col) = pos;

        if let Some(tile) = col
            .checked_sub(1)
            .and_then(|col| map.get(row).and_then(|tiles| tiles.get(col)))
        {
            matches!(tile, Tile::Horizontal | Tile::CornerF | Tile::CornerL)
        } else {
            false
        }
    }

    fn tile_print_time(tile: Tile) -> usize {
        match tile {
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::CornerF => 5,
            Tile::Corner7 => 7,
            Tile::CornerL => 11,
            Tile::CornerJ => 13,
            _ => 0,
        }
    }

    fn pos_factor(pos: Pos) -> usize {
        let (row, col) = pos;

        row + 1 + col * 1000
    }

    /// Calculates the print time for the entire `map`, based on [tile_print_time] and [pos_factor].
    fn map_print_time(map: &[Vec<Tile>]) -> usize {
        map.iter()
            .enumerate()
            .map(|(row, tiles)| {
                tiles
                    .iter()
                    .enumerate()
                    .map(|(col, tile)| tile_print_time(*tile) * pos_factor((row, col)))
                    .sum::<usize>()
            })
            .sum()
    }

    fn deduce_circuit(map: &mut [Vec<Tile>]) -> Result<()> {
        let candidates = get_candidates(map)?;

        dfs_lay_tracks(candidates, map)
    }

    fn get_candidates(map: &[Vec<Tile>]) -> Result<Vec<(Pos, Vec<Tile>)>> {
        let mut candidates: Vec<(Pos, Vec<Tile>)> = Default::default();

        for (row, tiles) in map.iter().enumerate() {
            for (col, tile) in tiles.iter().enumerate() {
                if *tile != Tile::Damaged {
                    continue;
                }

                let pos = (row, col);
                let mut pos_candidates = Vec::new();

                for candidate in [
                    Tile::Vertical,
                    Tile::Horizontal,
                    Tile::CornerF,
                    Tile::Corner7,
                    Tile::CornerL,
                    Tile::CornerJ,
                ] {
                    if can_fit(pos, candidate, map) {
                        pos_candidates.push(candidate);
                    }
                }

                if pos_candidates.is_empty() {
                    bail!("Cannot find any suitable candidate for: ({}, {})", row, col);
                } else {
                    candidates.push((pos, pos_candidates));
                }
            }
        }

        Ok(candidates)
    }

    /// Completes the `map` by iteratively replacing [Tile::Damaged] tiles with candidates and
    /// backtracking.
    fn dfs_lay_tracks(candidates: Vec<(Pos, Vec<Tile>)>, map: &mut [Vec<Tile>]) -> Result<()> {
        fn set(pos: Pos, candidate: Tile, map: &mut [Vec<Tile>]) -> Result<()> {
            let (row, col) = pos;

            if let Some(tile) = map.get_mut(row).and_then(|tiles| tiles.get_mut(col)) {
                *tile = candidate;

                Ok(())
            } else {
                Err(anyhow!("Cannot set ({}, {}) to {:?}", row, col, candidate))
            }
        }

        fn reset(pos: Pos, map: &mut [Vec<Tile>]) -> Result<()> {
            set(pos, Tile::Damaged, map)
        }

        if candidates.is_empty() {
            return Ok(());
        }

        let (positions, pos_candidates): (Vec<_>, Vec<_>) = candidates.into_iter().unzip();
        let mut stack = vec![0; positions.len()]; // the *next* index to try fitting
        let mut stack_ptr = 0;

        loop {
            if stack_ptr == positions.len() {
                if verify_single_circuit(positions[stack_ptr - 1], map) {
                    return Ok(());
                }

                // Move back and try again.
                stack_ptr -= 1;
                reset(positions[stack_ptr], map)?;
            }

            // Try to find a next candidate for this Pos that fits.
            let pos = positions[stack_ptr];
            let mut fit_found = false;

            for (index, &candidate) in pos_candidates[stack_ptr]
                .iter()
                .enumerate()
                .skip(stack[stack_ptr])
            {
                if !can_fit(pos, candidate, map) {
                    continue;
                }

                // Set this candidate.
                set(pos, candidate, map)?;

                // Check if we hit a loop early.
                if get_circuit_length(pos, map).is_some_and(|_| stack_ptr + 1 != positions.len()) {
                    reset(pos, map)?;

                    continue;
                }

                stack[stack_ptr] = index + 1;
                stack_ptr += 1;

                // Reset the following index to 0.
                if stack_ptr < positions.len() {
                    stack[stack_ptr] = 0;
                }

                fit_found = true;

                break;
            }

            // If no candidate is found, backtrack.
            if !fit_found {
                if stack_ptr == 0 {
                    bail!("No valid circuit");
                }

                stack_ptr -= 1;
                reset(positions[stack_ptr], map)?;
            }
        }
    }

    /// Checks whether the given [Tile] can technically fit at the [Pos] in the `map`.
    fn can_fit(pos: Pos, tile: Tile, map: &[Vec<Tile>]) -> bool {
        let has_top_block = has_top_block(pos, map);
        let has_right_block = has_right_block(pos, map);
        let has_bottom_block = has_bottom_block(pos, map);
        let has_left_block = has_left_block(pos, map);
        let has_top_connection = has_top_connection(pos, map);
        let has_right_connection = has_right_connection(pos, map);
        let has_bottom_connection = has_bottom_connection(pos, map);
        let has_left_connection = has_left_connection(pos, map);

        match tile {
            Tile::Vertical => {
                !has_top_block && !has_bottom_block && !has_right_connection && !has_left_connection
            }
            Tile::Horizontal => {
                !has_right_block && !has_left_block && !has_top_connection && !has_bottom_connection
            }
            Tile::CornerF => {
                !has_right_block && !has_bottom_block && !has_top_connection && !has_left_connection
            }
            Tile::Corner7 => {
                !has_bottom_block && !has_left_block && !has_top_connection && !has_right_connection
            }
            Tile::CornerL => {
                !has_top_block && !has_right_block && !has_bottom_connection && !has_left_connection
            }
            Tile::CornerJ => {
                !has_top_block && !has_left_block && !has_right_connection && !has_bottom_connection
            }
            _ => false,
        }
    }

    /// Checks whether the `map` contains a single circuit.
    ///
    /// Conducts the trace beginning from the given `start_pos`.
    fn verify_single_circuit(start_pos: Pos, map: &[Vec<Tile>]) -> bool {
        let obstructions = map
            .iter()
            .map(|tiles| {
                tiles
                    .iter()
                    .filter(|tile| matches!(tile, Tile::Obstruction))
                    .count()
            })
            .sum::<usize>();
        let expected_steps = map.len() * map.len() - obstructions;

        get_circuit_length(start_pos, map).is_some_and(|steps| steps == expected_steps)
    }

    /// Finds the length of the circuit, by tracing from `start_pos`.
    ///
    /// Return None if the trace is not a closed loop.
    fn get_circuit_length(start_pos: Pos, map: &[Vec<Tile>]) -> Option<usize> {
        #[derive(Clone, Copy, Eq, PartialEq)]
        enum Direction {
            Up,
            Right,
            Down,
            Left,
        }

        fn exit(tile: Tile, enter: Direction) -> Option<Direction> {
            match (tile, enter) {
                (Tile::Vertical, Direction::Up) => Some(Direction::Up),
                (Tile::Vertical, Direction::Down) => Some(Direction::Down),
                (Tile::Horizontal, Direction::Right) => Some(Direction::Right),
                (Tile::Horizontal, Direction::Left) => Some(Direction::Left),
                (Tile::CornerF, Direction::Up) => Some(Direction::Right),
                (Tile::CornerF, Direction::Left) => Some(Direction::Down),
                (Tile::Corner7, Direction::Up) => Some(Direction::Left),
                (Tile::Corner7, Direction::Right) => Some(Direction::Down),
                (Tile::CornerL, Direction::Down) => Some(Direction::Right),
                (Tile::CornerL, Direction::Left) => Some(Direction::Up),
                (Tile::CornerJ, Direction::Right) => Some(Direction::Up),
                (Tile::CornerJ, Direction::Down) => Some(Direction::Left),
                _ => None,
            }
        }

        /// Derives the next set of [Pos] and enter [Direction], from on the current values.
        fn next_pos_and_enter(
            pos: Pos,
            enter: Direction,
            map: &[Vec<Tile>],
        ) -> Option<(Pos, Direction)> {
            let (row, col) = pos;

            let tile = map.get(row).and_then(|tiles| tiles.get(col))?;

            match exit(*tile, enter)? {
                Direction::Up => (row > 0).then_some(((row - 1, col), Direction::Up)),
                Direction::Right => {
                    (col + 1 < map.len()).then_some(((row, col + 1), Direction::Right))
                }
                Direction::Down => {
                    (row + 1 < map.len()).then_some(((row + 1, col), Direction::Down))
                }
                Direction::Left => (col > 0).then_some(((row, col - 1), Direction::Left)),
            }
        }

        let start_enter = match map
            .get(start_pos.0)
            .and_then(|tiles| tiles.get(start_pos.1))?
        {
            Tile::Vertical | Tile::CornerF | Tile::Corner7 => Direction::Up,
            Tile::CornerL | Tile::CornerJ => Direction::Down,
            Tile::Horizontal => Direction::Right,
            _ => return None,
        };

        let mut pos = start_pos;
        let mut enter = start_enter;
        let mut steps = 0;

        loop {
            let (next_pos, next_enter) = next_pos_and_enter(pos, enter, map)?;

            pos = next_pos;
            enter = next_enter;
            steps += 1;

            if pos == start_pos {
                return (enter == start_enter).then_some(steps);
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT_A: &str = "...#..
......
F...F.
L..7..
......
...#..";

        const INPUT_B: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

        #[test]
        fn example_1_a() {
            assert_eq!(part_1(INPUT_A).unwrap(), 290521);
        }

        #[test]
        fn example_1_b() {
            assert_eq!(part_1(INPUT_B).unwrap(), 1853455);
        }

        #[test]
        fn example_1_c() {
            let input = "F-7
|#|
L-J";

            assert_eq!(part_1(input).unwrap(), 50104);
        }

        #[test]
        fn example_2_a() {
            assert_eq!(part_2(INPUT_A).unwrap(), 662985);
        }

        #[test]
        fn example_2_b() {
            assert_eq!(part_2(INPUT_B).unwrap(), 2663193);
        }
    }
}
