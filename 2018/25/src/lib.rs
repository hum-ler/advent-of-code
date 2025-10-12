use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

mod solution {
    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let points = parse_input_into_points(input)?;

        let mut constellations: Vec<Constellation> = Vec::new();
        points.into_iter().for_each(|point| {
            let mut indices_to_merge = Vec::new();
            constellations
                .iter()
                .enumerate()
                .for_each(|(index, constellation)| {
                    if constellation
                        .iter()
                        .any(|other| in_same_constellation(&point, other))
                    {
                        indices_to_merge.push(index);
                    }
                });

            match indices_to_merge.len() {
                0 => constellations.push(vec![point]),
                1 => constellations[indices_to_merge[0]].push(point),
                _ => {
                    let mut merged_constellation = vec![point];

                    while let Some(index) = indices_to_merge.pop() {
                        merged_constellation.extend(constellations.remove(index));
                    }

                    constellations.push(merged_constellation);
                }
            }
        });

        Ok(constellations.len())
    }

    type Point = (i32, i32, i32, i32);
    type Constellation = Vec<Point>;

    fn parse_input_into_points(input: &str) -> Result<Vec<Point>> {
        input
            .lines()
            .map(|line| {
                let point = line
                    .split_terminator(',')
                    .map(str::parse)
                    .collect::<Result<Vec<_>, _>>()?;
                if point.len() != 4 {
                    return Err(anyhow!("Invalid point: {}", line));
                }

                Ok((point[0], point[1], point[2], point[3]))
            })
            .collect()
    }

    fn in_same_constellation(point: &Point, other: &Point) -> bool {
        point.0.abs_diff(other.0)
            + point.1.abs_diff(other.1)
            + point.2.abs_diff(other.2)
            + point.3.abs_diff(other.3)
            <= 3
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1_a() {
            let input = r"0,0,0,0
3,0,0,0
0,3,0,0
0,0,3,0
0,0,0,3
0,0,0,6
9,0,0,0
12,0,0,0";

            assert_eq!(part_1(input).unwrap(), 2);
        }

        #[test]
        fn example_1_b() {
            let input = r"-1,2,2,0
0,0,2,-2
0,0,0,-2
-1,2,0,0
-2,-2,-2,2
3,0,2,-1
-1,3,2,2
-1,0,-1,0
0,2,1,-2
3,0,0,0";

            assert_eq!(part_1(input).unwrap(), 4);
        }

        #[test]
        fn example_1_c() {
            let input = r"1,-1,0,1
2,0,-1,0
3,2,-1,0
0,0,3,1
0,0,-1,-1
2,3,-2,0
-2,2,0,0
2,-2,0,-1
1,-1,0,-1
3,2,0,2";

            assert_eq!(part_1(input).unwrap(), 3);
        }

        #[test]
        fn example_1_d() {
            let input = r"1,-1,-1,-2
-2,-2,0,1
0,2,1,3
-2,3,-2,1
0,2,3,-2
-1,-1,1,-2
0,-2,-1,0
-2,2,3,-1
1,2,2,0
-1,-2,0,-2";

            assert_eq!(part_1(input).unwrap(), 8);
        }
    }
}
