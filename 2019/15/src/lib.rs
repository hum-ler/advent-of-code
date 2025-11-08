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
        collections::{HashMap, VecDeque},
        sync::mpsc::RecvError,
        thread,
    };

    use anyhow::{Context, Result, anyhow, bail};
    use pathfinding::prelude::bfs;

    use aoc_2019_intcode::Intcode;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let map = explore_map(input)?;

        let oxygen = map
            .iter()
            .find_map(|(pos, tile)| (*tile == Tile::Oxygen).then_some(pos))
            .context("Cannot find oxygen system")?;

        shortest_path((0, 0), *oxygen, &map)
            .map(|shortest_path| shortest_path.len() - 1) // includes (0, 0)
            .context("Cannot find shortest path")
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let map = explore_map(input)?;

        let oxygen = map
            .iter()
            .find_map(|(pos, tile)| (*tile == Tile::Oxygen).then_some(pos))
            .context("Cannot find oxygen system")?;

        flood_oxygen(*oxygen, &map).context("Cannot find flood time")
    }

    /// (x, y)
    type Pos = (i32, i32);

    #[derive(Clone, Copy)]
    enum Direction {
        North = 1,
        South,
        West,
        East,
    }

    impl Direction {
        fn forward(&self, pos: Pos) -> Pos {
            match self {
                Self::North => (pos.0, pos.1 - 1),
                Self::South => (pos.0, pos.1 + 1),
                Self::West => (pos.0 - 1, pos.1),
                Self::East => (pos.0 + 1, pos.1),
            }
        }

        fn backward(&self, pos: Pos) -> Pos {
            match self {
                Self::North => (pos.0, pos.1 + 1),
                Self::South => (pos.0, pos.1 - 1),
                Self::West => (pos.0 + 1, pos.1),
                Self::East => (pos.0 - 1, pos.1),
            }
        }

        fn turn_right(&mut self) {
            *self = match self {
                Self::North => Self::East,
                Self::South => Self::West,
                Self::West => Self::North,
                Self::East => Self::South,
            }
        }
    }

    #[derive(Clone, Copy, PartialEq)]
    enum Tile {
        Wall,
        OpenSpace,
        Oxygen,
    }

    impl TryFrom<isize> for Tile {
        type Error = anyhow::Error;

        fn try_from(value: isize) -> std::result::Result<Self, Self::Error> {
            match value {
                0 => Ok(Self::Wall),
                1 => Ok(Self::OpenSpace),
                2 => Ok(Self::Oxygen),
                x => Err(anyhow!("Invalid tile: {}", x)),
            }
        }
    }

    /// Gets the 4 neighbour positions.
    fn neighbours(pos: Pos) -> [Pos; 4] {
        [
            (pos.0, pos.1 - 1),
            (pos.0 + 1, pos.1),
            (pos.0, pos.1 + 1),
            (pos.0 - 1, pos.1),
        ]
    }

    /// Explores the map fully.
    fn explore_map(program: &str) -> Result<HashMap<Pos, Tile>> {
        // Start up the program.
        let (mut intcode, input_stream, output_stream) = Intcode::new(program)?;
        let join_handle = thread::spawn(move || intcode.run());

        // Helper function that converts a direction into tile.
        let probe = |direction: Direction| -> Result<Tile> {
            input_stream.send(direction as isize)?;

            match output_stream.recv() {
                Ok(output) => output.try_into(),
                Err(_) => Err(anyhow!("output_stream disconnected")),
            }
        };

        let mut pos = (0, 0);
        let mut direction = Direction::North;
        let mut frontier: Vec<Pos> = Vec::new(); // unexplored
        let mut explored: HashMap<Pos, Tile> = HashMap::new(); // explored
        explored.entry(pos).or_insert(Tile::OpenSpace);

        // Main exploration loop.
        'exploration: loop {
            // Keep track of reachable unexplored positions.
            frontier.extend(
                neighbours(pos)
                    .into_iter()
                    .filter(|neighbour| {
                        !explored.contains_key(neighbour) && !frontier.contains(neighbour)
                    })
                    .collect::<Vec<_>>(),
            );

            // Attempt to move one step.
            match probe(direction)? {
                Tile::Wall => {
                    explored.entry(direction.forward(pos)).or_insert(Tile::Wall);

                    if let Some(index) = frontier.iter().position(|p| *p == direction.forward(pos))
                    {
                        frontier.remove(index);
                    }
                }
                tile => {
                    pos = direction.forward(pos);
                    explored.entry(pos).or_insert(tile);

                    if let Some(index) = frontier.iter().position(|p| *p == pos) {
                        frontier.remove(index);
                    }
                }
            }

            // If the next pos ahead is already explored / blocked, rotate until we can move.
            for _ in 0..4 {
                match explored.get(&direction.forward(pos)) {
                    Some(_) => direction.turn_right(),
                    None => continue 'exploration,
                }
            }

            // No more unexplored neighbours, navigate to the last frontier pos added. This isn't
            // necessarily the closest one, but it should be relatively near.
            if let Some(last_unexplored) = frontier.pop() {
                // Temporarily include last_unexplored so that path finding works.
                explored.entry(last_unexplored).or_insert(Tile::OpenSpace);

                let mut instructions = navigate_to_pos(pos, last_unexplored, &explored)
                    .with_context(|| {
                        format!("Cannot navigate from {:?} to {:?}", pos, last_unexplored)
                    })?;
                if instructions.len() < 2 {
                    bail!("Unexpected instructions length: {}", instructions.len());
                }

                // Remove temporary add.
                explored.remove(&last_unexplored);

                // The last instruction will be facing last_unexplored.
                direction = instructions.pop().context("Cannot pop instruction")?;

                // The pos just before last_unexplored.
                pos = direction.backward(last_unexplored);

                // Dispatch the rest of the instructions.
                for instruction in instructions {
                    if probe(instruction)? == Tile::Wall {
                        bail!("Unexpectedly ran into a wall");
                    }
                }
            } else {
                // No more unexplored positions!
                break;
            }
        }

        // Shut down the program.
        drop(input_stream);
        match join_handle.join().map_err(|error| anyhow!("{:?}", error))? {
            Ok(_) => {}
            Err(error) => {
                let Some(RecvError { .. }) = error.downcast_ref() else {
                    return Err(error);
                };
            }
        }

        Ok(explored)
    }

    /// Finds the shortest path from start to end.
    fn shortest_path(start: Pos, end: Pos, map: &HashMap<Pos, Tile>) -> Option<Vec<Pos>> {
        bfs(&start, |node| successors(node, map), |node| *node == end)
    }

    fn successors(node: &Pos, map: &HashMap<Pos, Tile>) -> Vec<Pos> {
        [
            (node.0, node.1 - 1),
            (node.0 + 1, node.1),
            (node.0, node.1 + 1),
            (node.0 - 1, node.1),
        ]
        .into_iter()
        .filter(|pos| matches!(map.get(pos), Some(Tile::OpenSpace) | Some(Tile::Oxygen)))
        .collect()
    }

    /// Finds the shortest path from start to end, in directions.
    ///
    /// Return None if no shortest path cannot be found.
    fn navigate_to_pos(start: Pos, end: Pos, map: &HashMap<Pos, Tile>) -> Option<Vec<Direction>> {
        shortest_path(start, end, map)?
            .windows(2)
            .map(
                |window| match (window[1].0 - window[0].0, window[1].1 - window[0].1) {
                    (0, -1) => Some(Direction::North),
                    (1, 0) => Some(Direction::East),
                    (0, 1) => Some(Direction::South),
                    (-1, 0) => Some(Direction::West),
                    _ => None,
                },
            )
            .collect()
    }

    /// Finds the time taken to flood the map with oxygen.
    fn flood_oxygen(start: Pos, map: &HashMap<Pos, Tile>) -> Option<u32> {
        // Do bfs.

        let mut flood_time = HashMap::new();
        let mut flood_queue = VecDeque::from([(start, 0)]);
        while let Some((pos, time)) = flood_queue.pop_front() {
            flood_time.entry(pos).or_insert(time);

            flood_queue.extend(neighbours(pos).into_iter().filter_map(|pos| {
                (!flood_time.contains_key(&pos) && map.get(&pos) == Some(&Tile::OpenSpace))
                    .then_some((pos, time + 1))
            }));
        }

        flood_time.into_values().max()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_2() {
            let map = HashMap::from([
                ((-1, -3), Tile::Wall),
                ((0, -3), Tile::Wall),
                ((-2, -2), Tile::Wall),
                ((-1, -2), Tile::OpenSpace),
                ((0, -2), Tile::OpenSpace),
                ((1, -2), Tile::Wall),
                ((2, -2), Tile::Wall),
                ((-2, -1), Tile::Wall),
                ((-1, -1), Tile::OpenSpace),
                ((0, -1), Tile::Wall),
                ((1, -1), Tile::OpenSpace),
                ((2, -1), Tile::OpenSpace),
                ((3, -1), Tile::Wall),
                ((-2, 0), Tile::Wall),
                ((-1, 0), Tile::OpenSpace),
                ((0, 0), Tile::Oxygen),
                ((1, 0), Tile::OpenSpace),
                ((2, 0), Tile::Wall),
                ((-1, 1), Tile::Wall),
                ((0, 1), Tile::Wall),
                ((1, 1), Tile::Wall),
            ]);

            assert_eq!(flood_oxygen((0, 0), &map).unwrap(), 4);
        }
    }
}
