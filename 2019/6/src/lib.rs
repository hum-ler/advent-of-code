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

    use anyhow::{Context, Result};
    use pathfinding::prelude::bfs;

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let orbits = parse_input_into_orbits(input)?;

        Ok(count_orbits(&orbits))
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let orbits = parse_input_into_orbits(input)?;

        let start = orbits.get("YOU").copied().context("Cannot get start pos")?;
        let end = orbits.get("SAN").copied().context("Cannot get end pos")?;

        let edges = convert_orbits_into_edges(orbits);

        bfs(&start, |node| edges[node].clone(), |node| *node == end)
            .map(|shortest_path| shortest_path.len() - 1) // shortest_path includes start
            .context("Cannot find shortest path")
    }

    fn parse_input_into_orbits(input: &str) -> Result<HashMap<&str, &str>> {
        input
            .lines()
            .map(|line| {
                let (mass, satellite) = line.split_once(')').with_context(|| {
                    format!("Cannot split input into mass and satellite: {}", line)
                })?;

                Ok((satellite, mass))
            })
            .collect()
    }

    fn count_orbits(orbits: &HashMap<&str, &str>) -> u32 {
        let mut cache = HashMap::new();
        cache.entry("COM").or_default();

        orbits
            .keys()
            .map(|satellite| count_orbits_helper(satellite, orbits, &mut cache))
            .sum()
    }

    fn count_orbits_helper<'a>(
        satellite: &'a str,
        orbits: &HashMap<&'a str, &'a str>,
        cache: &mut HashMap<&'a str, u32>,
    ) -> u32 {
        if cache.contains_key(satellite) {
            return cache[satellite];
        }

        let count = 1 + count_orbits_helper(orbits[satellite], orbits, cache);
        *cache.entry(satellite).or_insert(count)
    }

    /// Converts orbits into bidirectional edges for searching.
    ///
    /// Skips the satellites "YOU" and "SAN", as these are not real masses.
    fn convert_orbits_into_edges<'a>(
        orbits: HashMap<&'a str, &'a str>,
    ) -> HashMap<&'a str, Vec<&'a str>> {
        let mut edges: HashMap<&str, Vec<&str>> = HashMap::new();

        for (satellite, mass) in orbits {
            if satellite == "YOU" || satellite == "SAN" {
                continue;
            }

            edges.entry(mass).or_default().push(satellite);
            edges.entry(satellite).or_default().push(mass);
        }

        edges
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"COM)B
B)C
C)D
D)E
E)F
B)G
G)H
D)I
E)J
J)K
K)L";

            assert_eq!(part_1(input).unwrap(), 42);
        }

        #[test]
        fn example_2() {
            let input = r"COM)B
B)C
C)D
D)E
E)F
B)G
G)H
D)I
E)J
J)K
K)L
K)YOU
I)SAN";

            assert_eq!(part_2(input).unwrap(), 4);
        }
    }
}
