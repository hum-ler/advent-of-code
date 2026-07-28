use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Context, Result, bail};
    use pathfinding::prelude::dijkstra;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let burrow = input.parse::<Burrow>()?;

        let success = burrow.define_success();

        dijkstra(&burrow, successors, |node| node == &success)
            .map(|(_, cost)| cost)
            .context("Cannot find shortest path")
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let mut burrow = input.parse::<Burrow>()?;

        // Extend the rooms.
        for (room, inserts) in [
            [Amphipod::D, Amphipod::D],
            [Amphipod::B, Amphipod::C],
            [Amphipod::A, Amphipod::B],
            [Amphipod::C, Amphipod::A],
        ]
        .into_iter()
        .enumerate()
        {
            if let Some(tail) = burrow.rooms[room].pop() {
                burrow.rooms[room].extend(inserts);
                burrow.rooms[room].push(tail);
            } else {
                bail!("Cannot pop room: {}", room);
            }
        }
        burrow.room_capacity = 4;

        let success = burrow.define_success();

        dijkstra(&burrow, successors, |node| node == &success)
            .map(|(_, cost)| cost)
            .context("Cannot find shortest path")
    }

    const ENERGIES: [usize; 4] = [1, 10, 100, 1000];

    #[repr(usize)]
    #[derive(Clone, Copy, Eq, Hash, PartialEq)]
    enum Amphipod {
        A = 0,
        B,
        C,
        D,
    }

    #[repr(usize)]
    #[derive(Clone, Copy)]
    enum Corridor {
        M = 0,
        N,
        O,
        P,
        Q,
        R,
        S,
    }

    #[repr(usize)]
    #[derive(Clone, Copy)]
    enum Room {
        A = 0,
        B,
        C,
        D,
    }

    /// All the possible passages from [Room]s to the [Corridor] positions.
    ///
    /// [(room_from, corridor_to, blockages, corridor_steps)]
    const PASSAGES_FROM_ROOM_TO_CORRIDOR: [(Room, Corridor, &[Corridor], usize); 28] = [
        (Room::A, Corridor::M, &[Corridor::N], 2),
        (Room::A, Corridor::N, &[], 1),
        (Room::A, Corridor::O, &[], 1),
        (Room::A, Corridor::P, &[Corridor::O], 3),
        (Room::A, Corridor::Q, &[Corridor::O, Corridor::P], 5),
        (
            Room::A,
            Corridor::R,
            &[Corridor::O, Corridor::P, Corridor::Q],
            7,
        ),
        (
            Room::A,
            Corridor::S,
            &[Corridor::O, Corridor::P, Corridor::Q, Corridor::R],
            8,
        ),
        (Room::B, Corridor::M, &[Corridor::O, Corridor::N], 4),
        (Room::B, Corridor::N, &[Corridor::O], 3),
        (Room::B, Corridor::O, &[], 1),
        (Room::B, Corridor::P, &[], 1),
        (Room::B, Corridor::Q, &[Corridor::P], 3),
        (Room::B, Corridor::R, &[Corridor::P, Corridor::Q], 5),
        (
            Room::B,
            Corridor::S,
            &[Corridor::P, Corridor::Q, Corridor::R],
            6,
        ),
        (
            Room::C,
            Corridor::M,
            &[Corridor::P, Corridor::O, Corridor::N],
            6,
        ),
        (Room::C, Corridor::N, &[Corridor::P, Corridor::O], 5),
        (Room::C, Corridor::O, &[Corridor::P], 3),
        (Room::C, Corridor::P, &[], 1),
        (Room::C, Corridor::Q, &[], 1),
        (Room::C, Corridor::R, &[Corridor::Q], 3),
        (Room::C, Corridor::S, &[Corridor::Q, Corridor::R], 4),
        (
            Room::D,
            Corridor::M,
            &[Corridor::Q, Corridor::P, Corridor::O, Corridor::N],
            8,
        ),
        (
            Room::D,
            Corridor::N,
            &[Corridor::Q, Corridor::P, Corridor::O],
            7,
        ),
        (Room::D, Corridor::O, &[Corridor::Q, Corridor::P], 5),
        (Room::D, Corridor::P, &[Corridor::Q], 3),
        (Room::D, Corridor::Q, &[], 1),
        (Room::D, Corridor::R, &[], 1),
        (Room::D, Corridor::S, &[Corridor::R], 2),
    ];

    /// All the possible passages from [Corridor] positions to the [Room]s.
    ///
    /// [(corridor_from, room_to, blockages, corridor_steps)]
    const PASSAGES_FROM_CORRIDOR_TO_ROOM: [(Corridor, Room, &[Corridor], usize); 28] = [
        (Corridor::M, Room::A, &[Corridor::N], 2),
        (Corridor::M, Room::B, &[Corridor::N, Corridor::O], 4),
        (
            Corridor::M,
            Room::C,
            &[Corridor::N, Corridor::O, Corridor::P],
            6,
        ),
        (
            Corridor::M,
            Room::D,
            &[Corridor::N, Corridor::O, Corridor::P, Corridor::Q],
            8,
        ),
        (Corridor::N, Room::A, &[], 1),
        (Corridor::N, Room::B, &[Corridor::O], 3),
        (Corridor::N, Room::C, &[Corridor::O, Corridor::P], 5),
        (
            Corridor::N,
            Room::D,
            &[Corridor::O, Corridor::P, Corridor::Q],
            7,
        ),
        (Corridor::O, Room::A, &[], 1),
        (Corridor::O, Room::B, &[], 1),
        (Corridor::O, Room::C, &[Corridor::P], 3),
        (Corridor::O, Room::D, &[Corridor::P, Corridor::Q], 5),
        (Corridor::P, Room::A, &[Corridor::O], 3),
        (Corridor::P, Room::B, &[], 1),
        (Corridor::P, Room::C, &[], 1),
        (Corridor::P, Room::D, &[Corridor::Q], 3),
        (Corridor::Q, Room::A, &[Corridor::P, Corridor::O], 5),
        (Corridor::Q, Room::B, &[Corridor::P], 3),
        (Corridor::Q, Room::C, &[], 1),
        (Corridor::Q, Room::D, &[], 1),
        (
            Corridor::R,
            Room::A,
            &[Corridor::Q, Corridor::P, Corridor::O],
            7,
        ),
        (Corridor::R, Room::B, &[Corridor::Q, Corridor::P], 5),
        (Corridor::R, Room::C, &[Corridor::Q], 3),
        (Corridor::R, Room::D, &[], 1),
        (
            Corridor::S,
            Room::A,
            &[Corridor::R, Corridor::Q, Corridor::P, Corridor::O],
            8,
        ),
        (
            Corridor::S,
            Room::B,
            &[Corridor::R, Corridor::Q, Corridor::P],
            6,
        ),
        (Corridor::S, Room::C, &[Corridor::R, Corridor::Q], 4),
        (Corridor::S, Room::D, &[Corridor::R], 2),
    ];

    #[derive(Clone, Eq, Hash, PartialEq)]
    /// Represent the state of the [Burrow].
    ///
    /// #############
    /// #MN.O.P.Q.RS#
    /// ###A#B#C#D###
    ///      ...
    ///   #A#B#C#D#
    ///   #########
    ///
    /// There are 7 legal stops on the corridor (M to S) and 4 rooms (A to D).
    struct Burrow {
        /// The legal stops on the [Corridor], indexed by the values of [Corridor::M] to [Corridor::S].
        corridor: [Option<Amphipod>; 7],

        /// The [Room]s, indexed by the values of [Room::A] to [Room::D].
        rooms: [Vec<Amphipod>; 4],

        /// The capacity of each [Room].
        room_capacity: usize,
    }

    impl std::str::FromStr for Burrow {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let lines = s.lines().collect::<Vec<_>>();
            if lines.len() != 5
                || lines[0] != "#############"
                || lines[1] != "#...........#"
                || !lines[4].starts_with("  #########")
            {
                bail!("Invalid input: {}", s);
            }

            let Some(lasts) = lines[2]
                .strip_prefix("###")
                .and_then(|s| s.strip_suffix("###"))
                .and_then(|s| {
                    s.split_terminator('#')
                        .map(|token| match token {
                            "A" => Some(Amphipod::A),
                            "B" => Some(Amphipod::B),
                            "C" => Some(Amphipod::C),
                            "D" => Some(Amphipod::D),
                            _ => None,
                        })
                        .collect::<Option<Vec<_>>>()
                })
            else {
                bail!("Cannot split input into lasts: {}", lines[2]);
            };
            if lasts.len() != 4 {
                bail!("Invalid tails line: {}", lines[2]);
            }

            let Some(firsts) = lines[3]
                .trim_start_matches([' ', '#'])
                .trim_end_matches([' ', '#'])
                .split_terminator('#')
                .map(|token| match token {
                    "A" => Some(Amphipod::A),
                    "B" => Some(Amphipod::B),
                    "C" => Some(Amphipod::C),
                    "D" => Some(Amphipod::D),
                    _ => None,
                })
                .collect::<Option<Vec<_>>>()
            else {
                bail!("Cannot split input into firsts: {}", lines[3]);
            };
            if firsts.len() != 4 {
                bail!("Invalid firsts line: {}", lines[3]);
            }

            Ok(Self {
                corridor: [None; 7],
                rooms: [
                    vec![firsts[0], lasts[0]],
                    vec![firsts[1], lasts[1]],
                    vec![firsts[2], lasts[2]],
                    vec![firsts[3], lasts[3]],
                ],
                room_capacity: 2,
            })
        }
    }

    impl Burrow {
        fn define_success(&self) -> Self {
            Self {
                corridor: [None; 7],
                rooms: [
                    vec![Amphipod::A; self.room_capacity],
                    vec![Amphipod::B; self.room_capacity],
                    vec![Amphipod::C; self.room_capacity],
                    vec![Amphipod::D; self.room_capacity],
                ],
                room_capacity: self.room_capacity,
            }
        }

        /// Pushes the given [Amphipod] into the [Room], if permitted.
        ///
        /// Returns the steps taken to exit the room.
        ///
        /// Returns None if:
        /// - `amphipod` does not belong in `room`;
        /// - pushing will block another amphipod from exiting;
        /// - `room` is full.
        fn push_into_room(&mut self, room: Room, amphipod: Amphipod) -> Option<usize> {
            if amphipod as usize != room as usize {
                return None;
            }

            if self.rooms[room as usize]
                .iter()
                .any(|amphipod| *amphipod as usize != room as usize)
            {
                return None;
            }

            if self.rooms[room as usize].len() >= self.room_capacity {
                return None;
            }

            let steps_taken = self.room_capacity - self.rooms[room as usize].len();

            self.rooms[room as usize].push(amphipod);

            Some(steps_taken)
        }

        /// Pops the [Room], if permitted.
        ///
        /// Returns the popped [Amphipod] and the steps taken to exit the room.
        ///
        /// Returns None if:
        /// - `room` contains only correct amphipods;
        /// - `room` is empty.
        fn pop_from_room(&mut self, room: Room) -> Option<(Amphipod, usize)> {
            if self.rooms[room as usize].is_empty() {
                return None;
            }

            if self.rooms[room as usize]
                .iter()
                .all(|amphipod| *amphipod as usize == room as usize)
            {
                return None;
            }

            assert!(self.room_capacity >= self.rooms[room as usize].len());

            let steps_taken = self.room_capacity - self.rooms[room as usize].len() + 1;

            self.rooms[room as usize]
                .pop()
                .map(|amphipod| (amphipod, steps_taken))
        }
    }

    fn successors(node: &Burrow) -> Vec<(Burrow, usize)> {
        let mut successors = Vec::new();

        for (room, corridor, blockages, corridor_steps) in PASSAGES_FROM_ROOM_TO_CORRIDOR {
            let mut burrow = node.to_owned();

            if burrow.corridor[corridor as usize].is_none()
                && blockages
                    .iter()
                    .all(|blockage| burrow.corridor[*blockage as usize].is_none())
                && let Some((amphipod, room_steps)) = burrow.pop_from_room(room)
            {
                let cost = (corridor_steps + room_steps) * ENERGIES[amphipod as usize];

                burrow.corridor[corridor as usize] = Some(amphipod);

                successors.push((burrow, cost));
            }
        }

        for (corridor, room, blockages, corridor_steps) in PASSAGES_FROM_CORRIDOR_TO_ROOM {
            let mut burrow = node.to_owned();

            if let Some(amphipod) = burrow.corridor[corridor as usize].take()
                && blockages
                    .iter()
                    .all(|blockage| burrow.corridor[*blockage as usize].is_none())
                && let Some(room_steps) = burrow.push_into_room(room, amphipod)
            {
                let cost = (corridor_steps + room_steps) * ENERGIES[amphipod as usize];

                successors.push((burrow, cost));
            }
        }

        successors
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "#############
#...........#
###B#C#B#D###
  #A#D#C#A#
  #########";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 12521);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 44169);
        }
    }
}
