use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::cmp::max;

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        // See https://www.redblobgames.com/grids/hexagons/#coordinates.
        //
        // Using axial coordinates:
        //     \ n  /
        //   nw +--+ ne       +s    -r
        //     /    \           \  /
        //   -+      +-    -q <-    -> +q
        //     \    /           /  \
        //   sw +--+ se       +r    -s
        //     / s  \
        // where:
        //   - s = -q + -r;
        //   - traverse(N) = r - 1;
        //   - traverse(NE) = q + 1, r - 1;
        //   - traverse(SE) = q + 1;
        //   - traverse(S) = r + 1;
        //   - traverse(SW) = q - 1, r + 1;
        //   - traverse(NW) = q - 1;
        //   - distance_from_origin(q, r, s) = max(abs(q), abs(r), abs(s));
        //   - distance_from_origin(q, r) = max(abs(q), abs(r), abs(q + r)).

        input
            .split_terminator(',')
            .try_fold(Pos::default(), traverse)
            .map(distance_from_origin)
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        input
            .split_terminator(',')
            .try_fold((Pos::default(), u32::MIN), |acc, direction| {
                let pos = traverse(acc.0, direction)?;
                let max_distance = max(acc.1, distance_from_origin(pos));

                Ok((pos, max_distance))
            })
            .map(|t| t.1)
    }

    /// (q, r)
    type Pos = (i32, i32);

    fn traverse(pos: Pos, direction: &str) -> Result<Pos> {
        let (q, r) = pos;

        match direction {
            "n" => Ok((q, r - 1)),
            "ne" => Ok((q + 1, r - 1)),
            "se" => Ok((q + 1, r)),
            "s" => Ok((q, r + 1)),
            "sw" => Ok((q - 1, r + 1)),
            "nw" => Ok((q - 1, r)),
            _ => Err(anyhow!("Invalid direction: {}", direction)),
        }
    }

    fn distance_from_origin(pos: Pos) -> u32 {
        let (q, r) = pos;

        max(
            max(q.unsigned_abs(), r.unsigned_abs()),
            (q + r).unsigned_abs(),
        )
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("ne,ne,ne").unwrap(), 3);
            assert_eq!(part_1("ne,ne,sw,sw").unwrap(), 0);
            assert_eq!(part_1("ne,ne,s,s").unwrap(), 2);
            assert_eq!(part_1("se,sw,se,sw,sw").unwrap(), 3);
        }
    }
}
