use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{cmp, collections::HashSet};

    use anyhow::{Result, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        // See https://www.redblobgames.com/grids/hexagons/#coordinates.
        //
        // Using axial coordinates (q, r):
        //            +q
        //       -r    |    -s
        //         \       /
        //
        //         /       \
        //       +s    |    +r
        //            -q
        //
        // where:
        //   - s = -q + -r;
        //   - traverse(E) = (q, r + 1);
        //   - traverse(SE) = (q - 1, r + 1);
        //   - traverse(SW) = (q - 1, r);
        //   - traverse(W) = (q, r - 1);
        //   - traverse(NW) = (q + 1, r - 1);
        //   - traverse(NE) = (q + 1, r);

        let black_tiles = init_black_tiles(input)?;

        Ok(black_tiles.len())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let mut black_tiles = init_black_tiles(input)?;

        for _ in 0..100 {
            black_tiles = process(black_tiles);
        }

        Ok(black_tiles.len())
    }

    /// (q, r)
    type Pos = (i32, i32);

    /// Follows the directions to traverse from ref_tile to the target tile.
    fn traverse(mut directions: &str, ref_tile: Pos) -> Result<Pos> {
        if !directions.is_ascii() {
            bail!("Invalid input (not ASCII): {}", directions);
        }

        let mut curr_tile = ref_tile;

        while !directions.is_empty() {
            if directions.starts_with('e') {
                curr_tile.1 += 1;

                directions = &directions[1..];
            } else if directions.starts_with("se") {
                curr_tile.0 -= 1;
                curr_tile.1 += 1;

                directions = &directions[2..];
            } else if directions.starts_with("sw") {
                curr_tile.0 -= 1;

                directions = &directions[2..];
            } else if directions.starts_with('w') {
                curr_tile.1 -= 1;

                directions = &directions[1..];
            } else if directions.starts_with("nw") {
                curr_tile.0 += 1;
                curr_tile.1 -= 1;

                directions = &directions[2..];
            } else if directions.starts_with("ne") {
                curr_tile.0 += 1;

                directions = &directions[2..];
            } else {
                bail!("Invalid next direction: {}", directions);
            }
        }

        Ok(curr_tile)
    }

    /// Derives the set of black tiles after following the given input directions.
    fn init_black_tiles(input: &str) -> Result<HashSet<Pos>> {
        let flipped_tiles = input
            .lines()
            .map(|line| traverse(line, (0, 0)))
            .collect::<Result<Vec<_>>>()?;

        let mut black_tiles = HashSet::new();

        for tile in flipped_tiles {
            if black_tiles.contains(&tile) {
                black_tiles.remove(&tile);
            } else {
                black_tiles.insert(tile);
            }
        }

        Ok(black_tiles)
    }

    /// Derives the 6 immediate neighbours around a [Pos].
    fn neighbours(pos: Pos) -> [Pos; 6] {
        let (q, r) = pos;

        [
            (q, r + 1),
            (q - 1, r + 1),
            (q - 1, r),
            (q, r - 1),
            (q + 1, r - 1),
            (q + 1, r),
        ]
    }

    /// Counts the num of immediate neighbours around a [Pos] that are black tiles.
    fn count_black_tile_neighbours(pos: Pos, black_tiles: &HashSet<Pos>) -> usize {
        neighbours(pos)
            .into_iter()
            .filter(|pos| black_tiles.contains(pos))
            .count()
    }

    /// Processes a single day for the exhibit.
    fn process(mut black_tiles: HashSet<Pos>) -> HashSet<Pos> {
        let snapshot = black_tiles.clone();
        let bounding_hex = bounding_hex(&snapshot);

        for pos in positions_in_range(bounding_hex) {
            match (
                snapshot.contains(&pos),
                count_black_tile_neighbours(pos, &snapshot),
            ) {
                (true, 0 | 3..) => {
                    black_tiles.remove(&pos);
                }
                (false, 2) => {
                    black_tiles.insert(pos);
                }
                _ => {}
            }
        }

        black_tiles
    }

    /// The bounding hexagon around a set of [Pos]s.
    ///
    /// [q_min, r_min, s_min, q_max, r_max, s_max]
    type BoundingHex = [i32; 6];

    /// Finds the bounding hexagon around the black tiles.
    fn bounding_hex(black_tiles: &HashSet<Pos>) -> BoundingHex {
        black_tiles.iter().fold(
            [i32::MAX, i32::MAX, i32::MAX, i32::MIN, i32::MIN, i32::MIN],
            |acc, pos| {
                let (q, r) = *pos;
                let s = -q - r;

                [
                    cmp::min(acc[0], q),
                    cmp::min(acc[1], r),
                    cmp::min(acc[2], s),
                    cmp::max(acc[3], q),
                    cmp::max(acc[4], r),
                    cmp::max(acc[5], s),
                ]
            },
        )
    }

    /// Lists the [Pos]s that are within range (+/- 1) of the bounding hexagon.
    fn positions_in_range(bounding_hex: BoundingHex) -> impl Iterator<Item = Pos> {
        let [q_min, r_min, s_min, q_max, r_max, s_max] = bounding_hex;

        (q_min - 1..=q_max + 1).flat_map(move |q| {
            let r_lowerbound = cmp::min(-q - s_max, r_min);
            let r_upperbound = cmp::max(-q - s_min, r_max);

            (r_lowerbound - 1..=r_upperbound + 1).map(move |r| (q, r))
        })
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"sesenwnenenewseeswwswswwnenewsewsw
neeenesenwnwwswnenewnwwsewnenwseswesw
seswneswswsenwwnwse
nwnwneseeswswnenewneswwnewseswneseene
swweswneswnenwsewnwneneseenw
eesenwseswswnenwswnwnwsewwnwsene
sewnenenenesenwsewnenwwwse
wenwwweseeeweswwwnwwe
wsweesenenewnwwnwsenewsenwwsesesenwne
neeswseenwwswnwswswnw
nenwswwsewswnenenewsenwsenwnesesenew
enewnwewneswsewnwswenweswnenwsenwsw
sweneswneswneneenwnewenewwneswswnese
swwesenesewenwneswnwwneseswwne
enesenwswwswneneswsenwnewswseenwsese
wnwnesenesenenwwnenwsewesewsesesew
nenewswnwewswnenesenwnesewesw
eneswnwswnwsenenwnwnwwseeswneewsenese
neswnwewnwnwseenwseesewsenwsweewe
wseweeenwnesenwwwswnew";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 10);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 2208);
        }
    }
}
