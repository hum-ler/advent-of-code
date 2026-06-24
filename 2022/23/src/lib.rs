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
        collections::{HashMap, HashSet, VecDeque},
    };

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let mut elves = parse_input_into_elves(input)?;

        let mut proposal_order = proposal_order();

        for _ in 0..10 {
            elves = spread(elves, &proposal_order);
            proposal_order.rotate_left(1);
        }

        Ok(count_empty_ground(&elves))
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let mut elves = parse_input_into_elves(input)?;

        let mut proposal_order = proposal_order();
        let mut rounds = 0;

        loop {
            let snapshot = elves.clone();

            elves = spread(elves, &proposal_order);
            proposal_order.rotate_left(1);

            rounds += 1;

            // Check for no elf movement.
            if snapshot == elves {
                return Ok(rounds);
            }
        }
    }

    /// (x, y)
    type Pos = (i32, i32);

    fn parse_input_into_elves(input: &str) -> Result<HashSet<Pos>> {
        input
            .lines()
            .enumerate()
            .flat_map(|(y, line)| {
                line.char_indices().flat_map(move |(x, ch)| match ch {
                    '#' => Some(Ok((x as i32, y as i32))),
                    '.' => None,
                    _ => Some(Err(anyhow!("Invalid tile: {}", ch))),
                })
            })
            .collect()
    }

    /// Checks whether the given [Pos] has no neighbours in the surrounding 8 positions.
    fn no_neighbours(pos: Pos, elves: &HashSet<Pos>) -> bool {
        let (x, y) = pos;

        [
            (x, y - 1),
            (x + 1, y - 1),
            (x + 1, y),
            (x + 1, y + 1),
            (x, y + 1),
            (x - 1, y + 1),
            (x - 1, y),
            (x - 1, y - 1),
        ]
        .into_iter()
        .all(|pos| !elves.contains(&pos))
    }

    #[derive(Clone, Copy, Debug)]
    enum ProposalDirection {
        North,
        South,
        West,
        East,
    }

    /// Proposes a [Pos] towards the given [ProposalDirection] if the 3 positions in proximity are
    /// empty.
    ///
    /// Returns None if any of the 3 positions are occupied.
    fn propose(pos: Pos, direction: ProposalDirection, elves: &HashSet<Pos>) -> Option<Pos> {
        let (x, y) = pos;

        match direction {
            ProposalDirection::North => [(x, y - 1), (x - 1, y - 1), (x + 1, y - 1)]
                .into_iter()
                .all(|pos| !elves.contains(&pos))
                .then_some((x, y - 1)),
            ProposalDirection::South => [(x, y + 1), (x - 1, y + 1), (x + 1, y + 1)]
                .into_iter()
                .all(|pos| !elves.contains(&pos))
                .then_some((x, y + 1)),
            ProposalDirection::West => [(x - 1, y), (x - 1, y - 1), (x - 1, y + 1)]
                .into_iter()
                .all(|pos| !elves.contains(&pos))
                .then_some((x - 1, y)),
            ProposalDirection::East => [(x + 1, y), (x + 1, y - 1), (x + 1, y + 1)]
                .into_iter()
                .all(|pos| !elves.contains(&pos))
                .then_some((x + 1, y)),
        }
    }

    /// Gets the list of [ProposalDirection]s in the expected initial order.
    fn proposal_order() -> VecDeque<ProposalDirection> {
        VecDeque::from([
            ProposalDirection::North,
            ProposalDirection::South,
            ProposalDirection::West,
            ProposalDirection::East,
        ])
    }

    /// Conducts one round of the elf spreading exercise.
    fn spread(
        mut elves: HashSet<Pos>,
        proposal_order: &VecDeque<ProposalDirection>,
    ) -> HashSet<Pos> {
        // [proposed_pos => [proposer_pos]]
        let mut proposals: HashMap<Pos, Vec<Pos>> = Default::default();

        for pos in &elves {
            if no_neighbours(*pos, &elves) {
                continue;
            }

            if let Some(proposed_pos) = proposal_order
                .iter()
                .find_map(|direction| propose(*pos, *direction, &elves))
            {
                proposals.entry(proposed_pos).or_default().push(*pos);
            }
        }

        proposals
            .into_iter()
            .filter(|(_, v)| v.len() == 1) // ignore positions with multiple proposers
            .for_each(|(proposed_pos, from_vec)| {
                elves.remove(&from_vec[0]);
                elves.insert(proposed_pos);
            });

        elves
    }

    /// Counts the empty ground tiles within the bounding box formed by the elves.
    fn count_empty_ground(elves: &HashSet<Pos>) -> usize {
        let (min_x, max_x, min_y, max_y) =
            elves
                .iter()
                .fold((i32::MAX, i32::MIN, i32::MAX, i32::MIN), |acc, pos| {
                    (
                        min(acc.0, pos.0),
                        max(acc.1, pos.0),
                        min(acc.2, pos.1),
                        max(acc.3, pos.1),
                    )
                });

        (max_x.abs_diff(min_x) as usize + 1) * (max_y.abs_diff(min_y) as usize + 1) - elves.len()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"....#..
..###.#
#...#.#
.#...##
#.###..
##.#.##
.#..#..";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 110);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 20);
        }
    }
}
