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
        cmp::max,
        collections::{HashMap, HashSet},
    };

    use anyhow::{Context, Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let pushes = parse_input_to_push_enum_iter(input)?;

        simulate(Shape::enum_iter(), pushes, 2022).context("Cannot get max height")
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        // Look a repeating cycle based on the established pattern of obstacles, the Shape, and the
        // Push direction.

        let pushes = parse_input_to_push_enum_iter(input)?;

        simulate_with_memory(Shape::enum_iter(), pushes, 1000000000000)
            .context("Cannot get max height")
    }

    #[derive(Clone, Copy)]
    enum Push {
        Left,
        Right,
    }

    impl TryFrom<char> for Push {
        type Error = anyhow::Error;

        fn try_from(value: char) -> std::result::Result<Self, Self::Error> {
            match value {
                '<' => Ok(Self::Left),
                '>' => Ok(Self::Right),
                _ => Err(anyhow!("Invalid push: {}", value)),
            }
        }
    }

    fn parse_input_to_push_enum_iter(input: &str) -> Result<impl Iterator<Item = (usize, Push)>> {
        Ok(input
            .chars()
            .map(Push::try_from)
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .enumerate()
            .cycle())
    }

    /// (x, y)
    type Pos = (u8, usize);

    /// Represents a shape that can be [Push]ed and dropped.
    ///
    /// The `@` character represents the bottom-left corner of the [Shape], referred to as the
    /// anchor position.
    #[derive(Clone, Copy, Eq, Hash, PartialEq)]
    enum Shape {
        /// ```text
        /// @###
        /// ```
        ///
        /// `@` = anchor.
        HorizontalBar,

        /// ```text
        /// .#.
        /// ###
        /// @#.
        /// ```
        ///
        /// `@` = anchor (does not occupy a space).
        Cross,

        /// ```text
        /// ..#
        /// ..#
        /// @##
        /// ```
        ///
        /// `@` = anchor.
        Corner,

        /// ```text
        /// #
        /// #
        /// #
        /// @
        /// ```
        ///
        /// `@` = anchor.
        VerticalBar,

        /// ```text
        /// ##
        /// @#
        /// ```
        ///
        /// `@` = anchor.
        Square,
    }

    impl Shape {
        /// Gets an enumerated [Iterator] that cycles through the [Shape]s.
        fn enum_iter() -> impl Iterator<Item = (usize, Self)> {
            [
                Self::HorizontalBar,
                Self::Cross,
                Self::Corner,
                Self::VerticalBar,
                Self::Square,
            ]
            .into_iter()
            .enumerate()
            .cycle()
        }

        /// Gets the [Pos]s that make up the [Shape].
        fn positions(&self, anchor: Pos) -> Vec<Pos> {
            let (x, y) = anchor;

            match self {
                Self::HorizontalBar => vec![(x, y), (x + 1, y), (x + 2, y), (x + 3, y)],
                Self::Cross => vec![
                    (x + 1, y + 2),
                    (x, y + 1),
                    (x + 1, y + 1),
                    (x + 2, y + 1),
                    (x + 1, y),
                ],
                Self::Corner => vec![
                    (x + 2, y + 2),
                    (x + 2, y + 1),
                    (x, y),
                    (x + 1, y),
                    (x + 2, y),
                ],
                Self::VerticalBar => vec![(x, y + 3), (x, y + 2), (x, y + 1), (x, y)],
                Self::Square => vec![(x, y + 1), (x + 1, y + 1), (x, y), (x + 1, y)],
            }
        }
    }

    #[derive(Default)]
    struct Chamber {
        obstacles: HashSet<Pos>,
        max_height: Option<usize>,
    }

    impl Chamber {
        /// Gets the next spawn point for a new [Shape] anchor.
        fn next_spawn_point(&self) -> Pos {
            let y = self.max_height.map_or(3, |height| height + 4);

            (2, y)
        }

        /// Checks whether the given [Pos]s can fit into the [Chamber].
        fn can_fit(&self, positions: impl IntoIterator<Item = Pos>) -> bool {
            positions
                .into_iter()
                .all(|pos| pos.0 < 7 && !self.obstacles.contains(&pos))
        }

        /// Locks in the given [Pos]s as [Chamber::obstacles].
        fn settle(&mut self, positions: impl IntoIterator<Item = Pos>) {
            positions.into_iter().for_each(|pos| {
                self.max_height = self
                    .max_height
                    .map(|height| max(height, pos.1))
                    .or(Some(pos.1));

                self.obstacles.insert(pos);
            });
        }

        /// Creates a checksum of [Chamber::obstacles] up to buffer_size rows from
        /// [Chamber::max_height].
        fn checksum(&self, buffer_size: usize) -> usize {
            // Count the sum of offsets (from the top-left) for the top buffer_size rows.

            let max_height = self.max_height.unwrap_or_default();

            self.obstacles.iter().fold(0, |acc, (x, y)| {
                if y + buffer_size > max_height {
                    acc + (max_height - y) * 7 + *x as usize
                } else {
                    acc
                }
            })
        }

        /// Cleans up [Pos]s in [Chamber::obstacles] that are no longer in use.
        ///
        /// Retains only the [Pos]s within buffer_size from [Chamber::max_height].
        fn clean_up(&mut self, buffer_size: usize) {
            let min_height = self
                .max_height
                .map_or(0, |height| height.saturating_sub(buffer_size));

            self.obstacles.retain(|pos| pos.1 > min_height);
        }
    }

    /// Simulates the dropping of [Shape]s into a [Chamber].
    ///
    /// Returns the max height of the stack of Shapes.
    fn simulate(
        mut enum_shapes: impl Iterator<Item = (usize, Shape)>,
        mut enum_pushes: impl Iterator<Item = (usize, Push)>,
        shape_count: usize,
    ) -> Option<usize> {
        let mut chamber = Chamber::default();

        for _ in 0..shape_count {
            spawn_and_settle_next_shape(&mut enum_shapes, &mut enum_pushes, &mut chamber)?;
        }

        chamber.max_height.map(|height| height + 1)
    }

    /// Simulates the dropping of [Shape]s into a [Chamber].
    ///
    /// Returns the max height of the stack of Shapes.
    fn simulate_with_memory(
        mut enum_shapes: impl Iterator<Item = (usize, Shape)>,
        mut enum_pushes: impl Iterator<Item = (usize, Push)>,
        shape_count: usize,
    ) -> Option<usize> {
        let mut chamber = Chamber::default();

        // Track the shape count and max height for the specific combination of Shape, Push and the
        // Chamber checksum.
        let mut history: HashMap<(usize, usize, usize), (usize, Option<usize>)> = HashMap::new();

        // Calculate the remaining number of Shapes that needs to be simulated, after we found the
        // pattern.
        let mut remaining_count = None;

        // Calculate the additional height that need to be added for the skipped simulation.
        let mut additional_height = None;

        // Start the normal simulation.
        for count in 0..shape_count {
            let (shape_index, push_index) =
                spawn_and_settle_next_shape(&mut enum_shapes, &mut enum_pushes, &mut chamber)?;

            let checksum = chamber.checksum(50);

            if let Some((prev_count, prev_height)) =
                history.get(&(shape_index, push_index, checksum))
            {
                // Found the repeating pattern.

                let cycle_len = count - prev_count;
                let cycle_height_increment = chamber.max_height? - (*prev_height)?;

                // shape_count is total len, not 0-based, so -1.
                remaining_count = Some((shape_count - 1 - count) % cycle_len);
                additional_height =
                    Some((shape_count - 1 - count) / cycle_len * cycle_height_increment);

                break;
            };

            *history
                .entry((shape_index, push_index, checksum))
                .or_default() = (count, chamber.max_height);

            // Optional cleanup.
            if count.is_multiple_of(1000) {
                chamber.clean_up(50);
            }
        }

        // Finish simulating the remaining Shapes.
        for _ in 0..remaining_count? {
            spawn_and_settle_next_shape(&mut enum_shapes, &mut enum_pushes, &mut chamber)?;
        }

        let additional_height = additional_height?;

        chamber
            .max_height
            .map(|height| height + additional_height + 1)
    }

    /// Spawns a new [Shape], pushes and drops it until it settles in the [Chamber].
    ///
    /// Returns the indices of the [Shape] and the final [Push] in their respective cycles.
    fn spawn_and_settle_next_shape(
        enum_shapes: &mut impl Iterator<Item = (usize, Shape)>,
        enum_pushes: &mut impl Iterator<Item = (usize, Push)>,
        chamber: &mut Chamber,
    ) -> Option<(usize, usize)> {
        let (shape_index, shape) = enum_shapes.next()?;

        let mut anchor = chamber.next_spawn_point();

        assert!(chamber.can_fit(shape.positions(anchor)));

        let push_index = loop {
            // Push

            let (push_index, push) = enum_pushes.next()?;

            let potential_anchor = match push {
                Push::Left => (anchor.0.saturating_sub(1), anchor.1),
                Push::Right => (anchor.0 + 1, anchor.1),
            };

            // Set the anchor only if there is no obstruction.
            if anchor != potential_anchor && chamber.can_fit(shape.positions(potential_anchor)) {
                anchor = potential_anchor;
            }

            // Drop

            // Cannot drop any further, just settle straightaway.
            if anchor.1 == 0 {
                break push_index;
            }

            let potential_anchor = (anchor.0, anchor.1.saturating_sub(1));

            // Dropping fails, so just break out and settle.
            if !chamber.can_fit(shape.positions(potential_anchor)) {
                break push_index;
            }

            // Set the anchor and loop back for another round.
            anchor = potential_anchor;
        };

        chamber.settle(shape.positions(anchor));

        Some((shape_index, push_index))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = ">>><<><>><<<>><>>><<<>>><<<><<<>><>><<>>";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 3068);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 1514285714288);
        }
    }
}
