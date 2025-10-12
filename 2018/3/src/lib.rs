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
        str::FromStr,
    };

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let claims = input.lines().map(str::parse).collect::<Result<Vec<_>>>()?;

        let bounding_box = bounding_box(&claims)?;
        let mut fabric =
            vec![vec![0; bounding_box.bottom_right.1 + 1]; bounding_box.bottom_right.0 + 1];

        for claim in claims {
            for pos in claim.iter() {
                fabric[pos.0][pos.1] += 1;
            }
        }

        Ok(fabric.into_iter().flatten().filter(|pos| *pos > 1).count())
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let claims = input
            .lines()
            .map(str::parse::<Claim>)
            .collect::<Result<Vec<_>>>()?;

        for claim in &claims {
            if claims
                .iter()
                .all(|other| claim == other || !claim.overlaps(other))
            {
                return Ok(claim.id);
            }
        }

        Err(anyhow!(
            "Cannot find claim that does not overlap any other claim"
        ))
    }

    /// (row, col)
    type Pos = (usize, usize);

    #[derive(PartialEq)]
    struct Area {
        top_left: Pos,
        bottom_right: Pos,
    }

    impl Area {
        /// Gets an iterator for every [Pos] in the [Area].
        fn iter(&self) -> impl Iterator<Item = Pos> {
            (self.top_left.0..=self.bottom_right.0)
                .flat_map(|row| (self.top_left.1..=self.bottom_right.1).map(move |col| (row, col)))
        }

        /// Checks whether this [Area] overlaps another area.
        fn overlaps(&self, other: &Area) -> bool {
            ((self.top_left.0..=self.bottom_right.0).contains(&other.top_left.0)
                || (self.top_left.0..=self.bottom_right.0).contains(&other.bottom_right.0)
                || (other.top_left.0..=other.bottom_right.0).contains(&self.top_left.0)
                || (other.top_left.0..=other.bottom_right.0).contains(&self.bottom_right.0))
                && ((self.top_left.1..=self.bottom_right.1).contains(&other.top_left.1)
                    || (self.top_left.1..=self.bottom_right.1).contains(&other.bottom_right.1)
                    || (other.top_left.1..=other.bottom_right.1).contains(&self.top_left.1)
                    || (other.top_left.1..=other.bottom_right.1).contains(&self.bottom_right.1))
        }
    }

    #[derive(PartialEq)]
    struct Claim {
        id: u32,
        area: Area,
    }

    impl Claim {
        /// Gets an iterator for every [Pos] in the [Claim].
        fn iter(&self) -> impl Iterator<Item = Pos> {
            self.area.iter()
        }

        /// Checks whether this [Claim] overlaps another claim.
        fn overlaps(&self, other: &Claim) -> bool {
            self.area.overlaps(&other.area)
        }
    }

    impl FromStr for Claim {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((id, pos)) = s.strip_prefix('#').and_then(|s| s.split_once(" @ ")) else {
                return Err(anyhow!("Cannot split input into ID and pos: {}", s));
            };

            let Some((anchor, dimensions)) = pos.split_once(": ") else {
                return Err(anyhow!(
                    "Cannot split input into anchor and dimensions: {}",
                    pos
                ));
            };

            let Some((left, top)) = anchor.split_once(',') else {
                return Err(anyhow!("Cannot split input into left and top: {}", anchor));
            };

            let Some((width, height)) = dimensions.split_once('x') else {
                return Err(anyhow!(
                    "Cannot split input into width and height: {}",
                    dimensions
                ));
            };

            let id = id.parse()?;
            let left = left.parse()?;
            let top = top.parse()?;
            let width = width.parse::<usize>()?;
            let height = height.parse::<usize>()?;

            Ok(Self {
                id,
                area: Area {
                    top_left: (top, left),
                    bottom_right: (top + height - 1, left + width - 1),
                },
            })
        }
    }

    /// Finds the minimal rectangular [Area] that covers all the given [Claim]s.
    fn bounding_box(claims: &[Claim]) -> Result<Area> {
        let (top_left, bottom_right) = claims.iter().fold(
            ((usize::MAX, usize::MAX), (usize::MIN, usize::MIN)),
            |acc, claim| {
                (
                    (
                        min(acc.0.0, claim.area.top_left.0),
                        min(acc.0.1, claim.area.top_left.1),
                    ),
                    (
                        max(acc.1.0, claim.area.bottom_right.0),
                        max(acc.1.1, claim.area.bottom_right.1),
                    ),
                )
            },
        );

        if bottom_right.0 < top_left.0 || bottom_right.1 < top_left.1 {
            return Err(anyhow!(
                "Invalid pos for top_left ({:?}) and bottom_right ({:?})",
                top_left,
                bottom_right
            ));
        }

        Ok(Area {
            top_left,
            bottom_right,
        })
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"#1 @ 1,3: 4x4
#2 @ 3,1: 4x4
#3 @ 5,5: 2x2";

            assert_eq!(part_1(input).unwrap(), 4);
        }

        #[test]
        fn example_2() {
            let input = r"#1 @ 1,3: 4x4
#2 @ 3,1: 4x4
#3 @ 5,5: 2x2";

            assert_eq!(part_2(input).unwrap(), 3);
        }
    }
}
