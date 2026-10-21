use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{cmp::Ordering, collections::HashSet, range::RangeInclusive};

    use anyhow::{Context, Result, bail};
    use itertools::{Either, Itertools};

    pub(super) fn part_1(input: &str) -> Result<u64> {
        let red_tiles = parse_input_into_red_tiles(input)?;

        red_tiles
            .iter()
            .array_combinations()
            .map(|[tile, other]| area_of_rectangle_between_tiles(tile, other))
            .max()
            .context("Cannot find max area")
    }

    pub(super) fn part_2(input: &str) -> Result<u64> {
        // A pair of red tiles will create either:
        //  (i) a rectangle made up of 2 vertical and 2 horizontal edges:
        //        R---+    +---R
        //        |XXX|    |XXX|
        //        |X X|    |X X|
        //        |XXX|    |XXX|
        //        +---R    R---+
        // (ii) a single vertical or horizontal line:
        //        R
        //        |
        //        |        R---R
        //        |
        //        R
        //
        // Consecutive red tiles in the input creates a boundary, alternating between vertical and
        // horizontal lines.
        //
        // For rectangles, we just need to check that:
        //  (i) the interior of the rectangle (marked as X above) never touches the boundary;
        // (ii) any X must be within the boundary.
        //
        // For lines, this is trickier:
        //     +--+        +--+        +--+        +--+
        //     |  |        |  |        |  |        |  |
        //   R-+  +-R    R-R  +-+    R-+  R-+    +-R  R-+
        //   |      |    |      |    |      |    |      |
        //   +------+    +------+    +------+    +------+
        //      OK          OK          OK          OK
        //
        //   R-+  +-R    R-R  +-+    R-+  R-+    +-R  R-+
        //   | |  | |    | |  | |    | |  | |    | |  | |
        //   | +--+ |    | +--+ |    | +--+ |    | +--+ |
        //   |      |    |      |    |      |    |      |
        //   +------+    +------+    +------+    +------+
        //    Not OK        OK        Not OK      Not OK
        //
        // We will ignore lines for now as their areas are pretty small and will not affect the
        // final result (for the input and example anyway).

        let mut red_tiles = parse_input_into_red_tiles(input)?;

        // Temporarily pad rhs with the first red tile to make windows work.
        if let Some(first_tile) = red_tiles.first() {
            red_tiles.push(*first_tile);
        }

        // Split up the vertical and horizontal boundary lines so that it saves time later when
        // checking for intersection with edges.
        let (vertical_lines, horizontal_lines): (HashSet<VerticalLine>, HashSet<HorizontalLine>) =
            red_tiles.windows(2).partition_map(|window| {
                match (window[0].0.cmp(&window[1].0), window[0].1.cmp(&window[1].1)) {
                    (Ordering::Less, Ordering::Equal) => {
                        Either::Right(((window[0].0..=window[1].0).into(), window[0].1))
                    }
                    (Ordering::Greater, Ordering::Equal) => {
                        Either::Right(((window[1].0..=window[0].0).into(), window[0].1))
                    }
                    (Ordering::Equal, Ordering::Less) => {
                        Either::Left((window[0].0, (window[0].1..=window[1].1).into()))
                    }
                    (Ordering::Equal, Ordering::Greater) => {
                        Either::Left((window[0].0, (window[1].1..=window[0].1).into()))
                    }
                    _ => unreachable!("Invalid consecutive red tiles"),
                }
            });

        // Remove the temporary red tile.
        red_tiles.pop();

        red_tiles
            .iter()
            .array_combinations()
            .filter(
                // Note that edges can be the same line (results in double-checking) or even overlap
                // (the range will be empty, hence effectively, no check is performed). That does
                // not affect the result.
                |[tile, other]| match (tile.0.cmp(&other.0), tile.1.cmp(&other.1)) {
                    (Ordering::Less, Ordering::Less) => {
                        // T-+
                        // | |
                        // +-O

                        let left_vertical_edge = (tile.0 + 1, (tile.1 + 1..=other.1 - 1).into());
                        let right_vertical_edge = (other.0 - 1, (tile.1 + 1..=other.1 - 1).into());
                        let top_horizontal_edge = ((tile.0 + 1..=other.0 - 1).into(), tile.1 + 1);
                        let bottom_horizontal_edge =
                            ((tile.0 + 1..=other.0 - 1).into(), other.1 - 1);
                        let top_left_corner = (tile.0 + 1, tile.1 + 1);

                        is_in_bounds(&top_left_corner, &vertical_lines)
                            && test_vertical_edge(&left_vertical_edge, &horizontal_lines)
                            && test_vertical_edge(&right_vertical_edge, &horizontal_lines)
                            && test_horizontal_edge(&top_horizontal_edge, &vertical_lines)
                            && test_horizontal_edge(&bottom_horizontal_edge, &vertical_lines)
                    }
                    (Ordering::Less, Ordering::Greater) => {
                        // +-O
                        // | |
                        // T-+

                        let left_vertical_edge = (tile.0 + 1, (other.1 + 1..=tile.1 - 1).into());
                        let right_vertical_edge = (other.0 - 1, (other.1 + 1..=tile.1 - 1).into());
                        let top_horizontal_edge = ((tile.0 + 1..=other.0 - 1).into(), other.1 + 1);
                        let bottom_horizontal_edge =
                            ((tile.0 + 1..=other.0 - 1).into(), tile.1 - 1);
                        let top_left_corner = (tile.0 + 1, other.1 + 1);

                        is_in_bounds(&top_left_corner, &vertical_lines)
                            && test_vertical_edge(&left_vertical_edge, &horizontal_lines)
                            && test_vertical_edge(&right_vertical_edge, &horizontal_lines)
                            && test_horizontal_edge(&top_horizontal_edge, &vertical_lines)
                            && test_horizontal_edge(&bottom_horizontal_edge, &vertical_lines)
                    }
                    (Ordering::Greater, Ordering::Less) => {
                        // +-T
                        // | |
                        // O-+

                        let left_vertical_edge = (other.0 + 1, (tile.1 + 1..=other.1 - 1).into());
                        let right_vertical_edge = (tile.0 - 1, (tile.1 + 1..=other.1 - 1).into());
                        let top_horizontal_edge = ((other.0 + 1..=tile.0 - 1).into(), tile.1 + 1);
                        let bottom_horizontal_edge =
                            ((other.0 + 1..=tile.0 - 1).into(), other.1 - 1);
                        let top_left_corner = (other.0 + 1, tile.1 + 1);

                        is_in_bounds(&top_left_corner, &vertical_lines)
                            && test_vertical_edge(&left_vertical_edge, &horizontal_lines)
                            && test_vertical_edge(&right_vertical_edge, &horizontal_lines)
                            && test_horizontal_edge(&top_horizontal_edge, &vertical_lines)
                            && test_horizontal_edge(&bottom_horizontal_edge, &vertical_lines)
                    }
                    (Ordering::Greater, Ordering::Greater) => {
                        // O-+
                        // | |
                        // +-T

                        let left_vertical_edge = (other.0 + 1, (other.1 + 1..=tile.1 - 1).into());
                        let right_vertical_edge = (tile.0 - 1, (other.1 + 1..=tile.1 - 1).into());
                        let top_horizontal_edge = ((other.0 + 1..=tile.0 - 1).into(), other.1 + 1);
                        let bottom_horizontal_edge =
                            ((other.0 + 1..=tile.0 - 1).into(), tile.1 - 1);
                        let top_left_corner = (other.0 + 1, other.1 + 1);

                        is_in_bounds(&top_left_corner, &vertical_lines)
                            && test_vertical_edge(&left_vertical_edge, &horizontal_lines)
                            && test_vertical_edge(&right_vertical_edge, &horizontal_lines)
                            && test_horizontal_edge(&top_horizontal_edge, &vertical_lines)
                            && test_horizontal_edge(&bottom_horizontal_edge, &vertical_lines)
                    }
                    (Ordering::Equal, Ordering::Equal) => {
                        unreachable!("Invalid red tiles combination")
                    }

                    // Ignore lines.
                    (Ordering::Equal, _) | (_, Ordering::Equal) => false,
                },
            )
            .map(|[tile, other]| area_of_rectangle_between_tiles(tile, other))
            .max()
            .context("Cannot find max confined area")
    }

    type X = u64;
    type Y = u64;
    type Pos = (X, Y);
    type Tile = Pos;
    type HorizontalLine = (RangeInclusive<X>, Y);
    type VerticalLine = (X, RangeInclusive<Y>);

    fn area_of_rectangle_between_tiles(tile: &Tile, other: &Tile) -> u64 {
        (tile.0.abs_diff(other.0) + 1) * (tile.1.abs_diff(other.1) + 1)
    }

    fn parse_input_into_red_tiles(input: &str) -> Result<Vec<Tile>> {
        input
            .lines()
            .map(|line| {
                let Some((x, y)) = line.split_once(',') else {
                    bail!("Cannot split input into x and y: {}", line);
                };

                let x = x.parse()?;
                let y = y.parse()?;

                Ok((x, y))
            })
            .collect()
    }

    /// Checks whether the given vertical and horizontal lines intersect.
    fn are_crossing_lines(vertical_line: &VerticalLine, horizontal_line: &HorizontalLine) -> bool {
        vertical_line.1.contains(&horizontal_line.1) && horizontal_line.0.contains(&vertical_line.0)
    }

    /// Checks whether the given vertical edge intersects with any of the horizontal boundary lines.
    fn test_vertical_edge(
        vertical_edge: &VerticalLine,
        horizontal_lines: &HashSet<HorizontalLine>,
    ) -> bool {
        horizontal_lines
            .iter()
            .all(|horizontal_line| !are_crossing_lines(vertical_edge, horizontal_line))
    }

    /// Checks whether the given horizontal edge intersects with any of the vertical boundary lines.
    fn test_horizontal_edge(
        horizontal_edge: &HorizontalLine,
        vertical_lines: &HashSet<VerticalLine>,
    ) -> bool {
        vertical_lines
            .iter()
            .all(|vertical_line| !are_crossing_lines(vertical_line, horizontal_edge))
    }

    /// Checks whether the given [Pos] lies within the tile boundaries.
    ///
    /// See https://en.wikipedia.org/wiki/Point_in_polygon.
    fn is_in_bounds(pos: &Pos, vertical_lines: &HashSet<VerticalLine>) -> bool {
        vertical_lines
            .iter()
            .filter(|vertical_line| {
                are_crossing_lines(vertical_line, &((0..=pos.0 - 1).into(), pos.1))
            })
            .count()
            & 1
            == 1
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"7,1
11,1
11,7
9,7
9,5
2,5
2,3
7,3";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 50);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 24);
        }
    }
}
