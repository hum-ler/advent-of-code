use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::HashMap;

    use anyhow::{Result, anyhow};
    use pathfinding::prelude::{strongly_connected_component, strongly_connected_components};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let connections = parse_input_into_connections(input)?;

        Ok(strongly_connected_component(&0, |node| connections[node].clone()).len())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let connections = parse_input_into_connections(input)?;
        let nodes = connections.keys().copied().collect::<Vec<_>>();

        Ok(strongly_connected_components(&nodes, |node| connections[node].clone()).len())
    }

    fn parse_input_into_connections(input: &str) -> Result<HashMap<u32, Vec<u32>>> {
        input
            .lines()
            .map(|line| {
                let Some((from, to)) = line.split_once(" <-> ") else {
                    return Err(anyhow!("Cannot split input into from and to: {}", line));
                };

                let from = from.parse()?;
                let to = to
                    .split_terminator(", ")
                    .map(str::parse)
                    .collect::<Result<Vec<_>, _>>()?;

                Ok((from, to))
            })
            .collect()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"0 <-> 2
1 <-> 1
2 <-> 0, 3, 4
3 <-> 2, 4
4 <-> 2, 3, 6
5 <-> 6
6 <-> 4, 5";

            assert_eq!(part_1(input).unwrap(), 6);
        }

        #[test]
        fn example_2() {
            let input = r"0 <-> 2
1 <-> 1
2 <-> 0, 3, 4
3 <-> 2, 4
4 <-> 2, 3, 6
5 <-> 6
6 <-> 4, 5";

            assert_eq!(part_2(input).unwrap(), 2);
        }
    }
}
