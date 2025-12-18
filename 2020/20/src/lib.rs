use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{array, str::FromStr};

    use anyhow::{Context, Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<u64> {
        let tiles = input
            .split_terminator("\n\n")
            .map(str::parse::<Tile>)
            .collect::<Result<Vec<_>>>()?;

        let corners = find_corners(&tiles);
        if corners.len() != 4 {
            bail!("Cannot find 4 corners");
        }

        Ok(corners.into_iter().map(|tile| tile.id).product())
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let tiles = input
            .split_terminator("\n\n")
            .map(str::parse::<Tile>)
            .collect::<Result<Vec<_>>>()?;

        let tiles = arrange_tiles(&tiles)?;
        let mut image = tiles_to_image(tiles);

        let mut sea_monsters = count_sea_monsters(&image);
        if sea_monsters == 0 {
            // Transpose and retry.
            image = transpose_image(image);

            sea_monsters = count_sea_monsters(&image);
        }

        if sea_monsters == 0 {
            bail!("Cannot find any sea monsters");
        }

        Ok(image.into_iter().map(u128::count_ones).sum::<u32>() - sea_monsters * 15)
    }

    #[derive(Clone)]
    struct Tile {
        /// The ID of the [Tile].
        id: u64,

        /// Index into 1 out of 8 variants (from D_4).
        ///
        /// See https://en.wikipedia.org/wiki/Dihedral_group_of_order_8.
        variant: usize,

        /// The 4 edges around the data, encoded as bits in u16.
        ///
        /// Bits are always encoded left-to-right or top-to-bottom, so that opposite edges from
        /// side-by-side [Tile]s can match up.
        ///
        /// [top_edge, right_edge, bottom_edge, left_edge]
        edges: [u16; 4],

        /// The data (without the edges) encoded as 8x8 bits in u64.
        ///
        /// Bits are encoded as left-to-right bytes, with the MSB being the top row, and the LSB
        /// being the bottom row.
        data: u64,
    }

    impl FromStr for Tile {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let lines = s.lines().collect::<Vec<_>>();
            if lines.len() != 11 {
                bail!("Invalid input (incorrect line count)");
            }

            let Some(Ok(id)) = lines[0]
                .strip_prefix("Tile ")
                .and_then(|s| s.strip_suffix(':'))
                .map(|s| s.parse::<u64>())
            else {
                bail!("Cannot extract ID from input: {}", lines[0])
            };

            let bits = lines
                .clone()
                .into_iter()
                .skip(1)
                .map(|line| {
                    if line.chars().count() != 10 {
                        bail!("Invalid bits (not a square)");
                    }

                    line.chars().try_fold(0u16, |acc, ch| match ch {
                        '#' => Ok((acc << 1) | 1),
                        '.' => Ok(acc << 1),
                        _ => Err(anyhow!("Invalid bit: {}", ch)),
                    })
                })
                .collect::<Result<Vec<_>>>()?;
            if bits.len() != 10 {
                bail!("Invalid bits (not a square)");
            }

            let borders = [
                // Top
                bits[0],
                // Right
                bits.iter().fold(0, |acc, bits| (acc << 1) | (bits & 1)),
                // Bottom
                bits[9],
                // Left
                bits.iter().fold(0, |acc, bits| (acc << 1) | (bits >> 9)),
            ];

            let data = array::from_fn(|row| ((bits[row + 1] >> 1) & 255) as u8);
            let data = u64::from_be_bytes(data); // place top row to the left

            Ok(Self {
                id,
                variant: 0,
                edges: borders,
                data,
            })
        }
    }

    impl Tile {
        /// Converts the [Tile] to the next variant.
        fn next_variant(self) -> Self {
            match self.variant {
                0..=2 | 4..=6 => self.rotate_90(),
                3 | 7 => self.flip_horizontal(),
                _ => unreachable!("Invalid variant: {}", self.variant),
            }
        }

        /// Rotates the [Tile] by 90 degrees.
        fn rotate_90(self) -> Self {
            let variant = (self.variant + 1) % 8;

            let edges = [
                self.edges[3].reverse_bits() >> 6,
                self.edges[0],
                self.edges[1].reverse_bits() >> 6,
                self.edges[2],
            ];

            Self {
                variant,
                edges,
                ..self
            }
        }

        /// Flips the [Tile] horizontally i.e. left-to-right along a vertical axis.
        fn flip_horizontal(self) -> Self {
            let variant = (self.variant + 1) % 8;

            let edges = [
                self.edges[0].reverse_bits() >> 6,
                self.edges[3],
                self.edges[2].reverse_bits() >> 6,
                self.edges[1],
            ];

            Self {
                variant,
                edges,
                ..self
            }
        }

        /// Transforms and extracts the actual data from the [Tile].
        fn data(&self) -> u64 {
            if self.variant > 7 {
                unreachable!("Invalid variant: {}", self.variant);
            }

            [a, a, a, b, a, a, a]
                .into_iter()
                .take(self.variant)
                .fold(self.data, |acc, func| func(acc))
        }
    }

    /// The rotate fn.
    ///
    /// This has the effect of rotating the bits 90 degs clockwise.
    fn a(data: u64) -> u64 {
        // Positions start from the bottom-right because we calculated the data in BE.
        let copy_bit = |bits: u64, src_pos: usize, dest_pos: usize| -> u8 {
            let mask = 1 << src_pos;

            if bits & mask == mask {
                1 << dest_pos
            } else {
                0
            }
        };

        let be_bytes = array::from_fn(|row| {
            (0..8).fold(0, |acc, col| {
                acc | copy_bit(data, col * 8 + 7 - row, 7 - col)
            })
        });

        u64::from_be_bytes(be_bytes)
    }

    /// The flip fn.
    ///
    /// This has the effect of reflecting the bits along a vertical axis.
    fn b(data: u64) -> u64 {
        let mut be_bytes = data.to_be_bytes();

        be_bytes
            .iter_mut()
            .for_each(|byte| *byte = byte.reverse_bits());

        u64::from_be_bytes(be_bytes)
    }

    /// Finds the corner [Tile]s that can only be neighbours (i.e. have matching edges) with exactly
    /// 2 other [Tile]s.
    fn find_corners(tiles: &[Tile]) -> Vec<&Tile> {
        let mut corners = Vec::new();

        for tile in tiles {
            let mut neighbours = Vec::new();

            for other in tiles {
                if neighbours.len() > 2 {
                    break;
                }

                if tile.id == other.id {
                    continue;
                }

                // Clone for mutation.
                let mut other = other.clone();

                loop {
                    if tile.edges.iter().any(|edge| other.edges.contains(edge)) {
                        neighbours.push(other.id);

                        break;
                    }

                    other = other.next_variant();
                    if other.variant == 0 {
                        break;
                    }
                }
            }

            if neighbours.len() == 2 {
                corners.push(tile);
            }
        }

        corners
    }

    /// Arranges the given [Tile]s into a square grid. Tiles will be rotated or flipped to ensure
    /// that the edges line up.
    fn arrange_tiles(tiles: &[Tile]) -> Result<Vec<Vec<Tile>>> {
        // Get the row / col count.
        let square_len = tiles.len().isqrt();
        if square_len * square_len != tiles.len() {
            bail!("Tiles cannot form a square");
        }

        // Grab any corner and rotate it to make it top-left.
        let corner_tile = find_corners(tiles)
            .pop()
            .cloned()
            .context("Cannot get a suitable top-left corner tile")?;
        let top_left = orient_top_left(corner_tile, tiles)?;

        // Maintain the pool of tiles left to be fitted.
        let mut remaining_tiles = tiles.to_vec();
        if let Some(pos) = remaining_tiles
            .iter()
            .position(|tile| tile.id == top_left.id)
        {
            remaining_tiles.swap_remove(pos);
        } else {
            bail!("Cannot remove top-left tile: {}", top_left.id);
        }

        // Set up the arrangement (rows of cols of tiles).
        let mut arrangement: Vec<Vec<Tile>> = vec![Vec::new(); square_len];
        arrangement[0].push(top_left);

        for row in 0..square_len {
            for col in 0..square_len {
                if row == 0 && col == 0 {
                    continue;
                }

                // Make sure that the tile above, or to the left, are already seated!
                let (top_edge, left_edge) = match (row, col) {
                    (0, _) => (None, Some(arrangement[row][col - 1].edges[1])),
                    (_, 0) => (Some(arrangement[row - 1][col].edges[2]), None),
                    _ => (
                        Some(arrangement[row - 1][col].edges[2]),
                        Some(arrangement[row][col - 1].edges[1]),
                    ),
                };

                let next_tile = fit(top_edge, left_edge, &remaining_tiles)?;
                arrangement[row].push(next_tile);

                // Remove next_tile from remaining_tiles to reduce the search space.
                if let Some(pos) = remaining_tiles
                    .iter()
                    .position(|tile| tile.id == arrangement[row][col].id)
                {
                    remaining_tiles.swap_remove(pos);
                } else {
                    bail!("Cannot remove tile: {}", arrangement[row][col].id);
                }
            }
        }

        Ok(arrangement)
    }

    /// Rotates the given corner [Tile], if necessary, to make it the top-left corner of the image.
    ///
    /// Makes use of the fact that [Tile::next_variant] will always return the 3 90-degree rotations
    /// first.
    fn orient_top_left(corner_tile: Tile, tiles: &[Tile]) -> Result<Tile> {
        // [top, right, bottom, left]
        let mut has_neighbours = [false; 4];

        for other in tiles {
            if corner_tile.id == other.id {
                continue;
            }

            // Clone for mutation.
            let mut other = other.clone();

            'outer: loop {
                for (index, has_neighbour) in has_neighbours.iter_mut().enumerate() {
                    if *has_neighbour {
                        continue;
                    }

                    if other.edges.contains(&corner_tile.edges[index]) {
                        *has_neighbour = true;

                        break 'outer;
                    }
                }

                other = other.next_variant();
                if other.variant == 0 {
                    break;
                }
            }
        }

        // Return the correct variant based on orientation.
        match has_neighbours {
            [true, true, false, false] => Ok(corner_tile.next_variant()),
            [false, true, true, false] => Ok(corner_tile),
            [false, false, true, true] => {
                Ok(corner_tile.next_variant().next_variant().next_variant())
            }
            [true, false, false, true] => Ok(corner_tile.next_variant().next_variant()),
            _ => Err(anyhow!(
                "Invalid corner tile (not exactly 2 neighbours or neighbours are not adjacent)"
            )),
        }
    }

    /// Finds the [Tile] and specific variant that matches the given top and left edges.
    fn fit(top_edge: Option<u16>, left_edge: Option<u16>, tiles: &[Tile]) -> Result<Tile> {
        if top_edge.is_none() && left_edge.is_none() {
            bail!("Cannot fit if both edges are not provided");
        }

        for tile in tiles {
            let mut variant = tile.clone();

            loop {
                if top_edge.is_none_or(|top_edge| variant.edges[0] == top_edge)
                    && left_edge.is_none_or(|left_edge| variant.edges[3] == left_edge)
                {
                    return Ok(variant);
                }

                variant = variant.next_variant();
                if variant.variant == 0 {
                    break;
                }
            }
        }

        Err(anyhow!("Cannot find a tile that fits the given edges"))
    }

    /// Converts the given square grid of [Tile]s into seqs of bits stored in u128s.
    ///
    /// Each u128 encodes 1 row in the image.
    ///
    /// Assumes that the given tiles are in a perfect square.
    fn tiles_to_image(tiles: Vec<Vec<Tile>>) -> Vec<u128> {
        tiles
            .into_iter()
            .flat_map(|row| {
                row.into_iter().fold(vec![0; 8], |mut acc, tile| {
                    let data = tile.data();
                    let bytes = data.to_be_bytes();

                    // Avoid reallocating.
                    (0..8).for_each(|index| acc[index] = acc[index] << 8 | bytes[index] as u128);

                    acc
                })
            })
            .collect()
    }

    /// Transposes the given image i.e. rows become cols, cols become rows.
    fn transpose_image(image: Vec<u128>) -> Vec<u128> {
        let square_len = image.len();

        (0..square_len)
            .map(|row| {
                let col = square_len - 1 - row;
                let mask = 1 << col;

                image
                    .iter()
                    .fold(0, |acc, bits| (acc << 1) | ((bits & mask) >> col))
            })
            .collect()
    }

    /// Counts the num of sea monsters in the image.
    ///
    /// Sea monsters can be flipped vertically or horizontally.
    fn count_sea_monsters(image: &[u128]) -> u32 {
        // Sea monster variants:
        //
        //                   O    O
        // O    OO    OO    OOO  OOO    OO    OO    O
        //  O  O  O  O  O  O        O  O  O  O  O  O
        //
        //  O  O  O  O  O  O        O  O  O  O  O  O
        // O    OO    OO    OOO  OOO    OO    OO    O
        //                   O    O
        //
        // We can look for all occurrences of the bottom row (6 bits, 2-spaces apart, mask: 37449)
        // from the image and then check each occurrence to see if it is a real sea monster.
        //
        // We are going to assume that all the sea monsters (if there are any) will be in the same
        // orientation. So, once we find the first monster, we can just skip checking the other 3
        // variants.

        // [(row, offset_from_right)]
        let positions = image
            .iter()
            .enumerate()
            .flat_map(|(row, bits)| {
                (1..image.len() - 16).filter_map(move |offset| {
                    let mask = 37449 << offset;

                    (bits & mask == mask).then_some((row, offset))
                })
            })
            .collect::<Vec<_>>();

        let mut monsters_found = 0;
        let mut variant: Option<u8> = None;

        positions.into_iter().for_each(|(row, offset_from_right)| {
            //                   O
            // O    OO    OO    OOO
            //  O  O  O  O  O  O
            if variant.is_none_or(|variant| variant == 0) && row >= 2 && offset_from_right >= 3 {
                let top_row_mask = 2;
                let middle_row_mask = 549255;

                if (image[row - 2] >> (offset_from_right - 3)) & top_row_mask == top_row_mask
                    && (image[row - 1] >> (offset_from_right - 3)) & middle_row_mask
                        == middle_row_mask
                {
                    monsters_found += 1;
                    variant = Some(0);
                }
            }

            //  O
            // OOO    OO    OO    O
            //    O  O  O  O  O  O
            if variant.is_none_or(|variant| variant == 1) && row >= 2 && offset_from_right >= 1 {
                let top_row_mask = 262144;
                let middle_row_mask = 923745;

                if (image[row - 2] >> (offset_from_right - 1)) & top_row_mask == top_row_mask
                    && (image[row - 1] >> (offset_from_right - 1)) & middle_row_mask
                        == middle_row_mask
                {
                    monsters_found += 1;
                    variant = Some(1);
                }
            }

            //    O  O  O  O  O  O
            // OOO    OO    OO    O
            //  O
            if variant.is_none_or(|variant| variant == 2)
                && row <= image.len() - 2
                && offset_from_right >= 1
            {
                let bottom_row_mask = 262144;
                let middle_row_mask = 923745;

                if (image[row + 2] >> (offset_from_right - 1)) & bottom_row_mask == bottom_row_mask
                    && (image[row + 1] >> (offset_from_right - 1)) & middle_row_mask
                        == middle_row_mask
                {
                    monsters_found += 1;
                    variant = Some(2);
                }
            }

            //  O  O  O  O  O  O
            // O    OO    OO    OOO
            //                   O
            if variant.is_none_or(|variant| variant == 3)
                && row <= image.len() - 2
                && offset_from_right >= 3
            {
                let bottom_row_mask = 2;
                let middle_row_mask = 549255;

                if (image[row + 2] >> (offset_from_right - 3)) & bottom_row_mask == bottom_row_mask
                    && (image[row + 1] >> (offset_from_right - 3)) & middle_row_mask
                        == middle_row_mask
                {
                    monsters_found += 1;
                    variant = Some(3);
                }
            }
        });

        monsters_found
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"Tile 2311:
..##.#..#.
##..#.....
#...##..#.
####.#...#
##.##.###.
##...#.###
.#.#.#..##
..#....#..
###...#.#.
..###..###

Tile 1951:
#.##...##.
#.####...#
.....#..##
#...######
.##.#....#
.###.#####
###.##.##.
.###....#.
..#.#..#.#
#...##.#..

Tile 1171:
####...##.
#..##.#..#
##.#..#.#.
.###.####.
..###.####
.##....##.
.#...####.
#.##.####.
####..#...
.....##...

Tile 1427:
###.##.#..
.#..#.##..
.#.##.#..#
#.#.#.##.#
....#...##
...##..##.
...#.#####
.#.####.#.
..#..###.#
..##.#..#.

Tile 1489:
##.#.#....
..##...#..
.##..##...
..#...#...
#####...#.
#..#.#.#.#
...#.#.#..
##.#...##.
..##.##.##
###.##.#..

Tile 2473:
#....####.
#..#.##...
#.##..#...
######.#.#
.#...#.#.#
.#########
.###.#..#.
########.#
##...##.#.
..###.#.#.

Tile 2971:
..#.#....#
#...###...
#.#.###...
##.##..#..
.#####..##
.#..####.#
#..#.#..#.
..####.###
..#.#.###.
...#.#.#.#

Tile 2729:
...#.#.#.#
####.#....
..#.#.....
....#..#.#
.##..##.#.
.#.####...
####.#.#..
##.####...
##..#.##..
#.##...##.

Tile 3079:
#.#.#####.
.#..######
..#.......
######....
####.#..#.
.#...#.##.
#.#####.##
..#.###...
..#.......
..#.###...";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 20899048083289);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 273);
        }
    }
}
