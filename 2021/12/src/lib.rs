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

    use anyhow::{Result, anyhow, bail};
    use pathfinding::prelude::count_paths;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let connections = parse_input_into_connections(input)?;

        Ok(count_paths(
            Node {
                id: Cave::Small("start"),
                visited_small_caves: Vec::new(),
                allow_double_visit: false,
            },
            |node| successors(node, &connections),
            |node| node.id == Cave::Small("end"),
        ))
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let connections = parse_input_into_connections(input)?;

        Ok(count_paths(
            Node {
                id: Cave::Small("start"),
                visited_small_caves: Vec::new(),
                allow_double_visit: true,
            },
            |node| successors(node, &connections),
            |node| node.id == Cave::Small("end"),
        ))
    }

    #[derive(Clone, Copy, Eq, Hash, PartialEq)]
    enum Cave<'a> {
        Big(&'a str),
        Small(&'a str),
    }

    impl<'a> TryFrom<&'a str> for Cave<'a> {
        type Error = anyhow::Error;

        fn try_from(value: &'a str) -> std::result::Result<Self, Self::Error> {
            if value.chars().all(char::is_uppercase) {
                Ok(Self::Big(value))
            } else if value.chars().all(char::is_lowercase) {
                Ok(Self::Small(value))
            } else {
                Err(anyhow!("Invalid input: {}", value))
            }
        }
    }

    fn parse_input_into_connections(input: &'_ str) -> Result<HashMap<Cave<'_>, Vec<Cave<'_>>>> {
        let mut connections: HashMap<Cave, Vec<Cave>> = Default::default();

        for line in input.lines() {
            let Some((from, to)) = line.split_once('-') else {
                bail!("Cannot split input into from and to: {}", line);
            };

            let from = from.try_into()?;
            let to = to.try_into()?;

            connections.entry(from).or_default().push(to);
            connections.entry(to).or_default().push(from);
        }

        Ok(connections)
    }

    #[derive(Clone, Eq, Hash, PartialEq)]
    struct Node<'a> {
        id: Cave<'a>,
        visited_small_caves: Vec<&'a str>,
        allow_double_visit: bool,
    }

    fn successors<'a>(
        node: &Node<'a>,
        connections: &HashMap<Cave<'a>, Vec<Cave<'a>>>,
    ) -> Vec<Node<'a>> {
        let Node {
            id,
            visited_small_caves,
            allow_double_visit,
        } = node;

        connections.get(id).map_or(Vec::new(), |connections| {
            connections
                .iter()
                .flat_map(|connection| match connection {
                    // Always allow big caves.
                    Cave::Big(_) => Some(Node {
                        id: *connection,
                        ..node.clone()
                    }),

                    // Always reject "start".
                    Cave::Small("start") => None,

                    // Always reject visited small caves unless double visit is allowed.
                    Cave::Small(small_cave) if visited_small_caves.contains(small_cave) => {
                        allow_double_visit.then(|| {
                            let mut visited_small_caves = visited_small_caves.clone();
                            visited_small_caves.push(*small_cave);
                            visited_small_caves.sort_unstable();

                            Node {
                                id: *connection,
                                visited_small_caves,
                                allow_double_visit: false,
                            }
                        })
                    }

                    // Unvisited small cave.
                    Cave::Small(small_cave) => {
                        let mut visited_small_caves = visited_small_caves.clone();
                        visited_small_caves.push(*small_cave);
                        visited_small_caves.sort_unstable();

                        Some(Node {
                            id: *connection,
                            visited_small_caves,
                            allow_double_visit: *allow_double_visit,
                        })
                    }
                })
                .collect()
        })
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT_A: &str = r"start-A
start-b
A-c
A-b
b-d
A-end
b-end";

        const INPUT_B: &str = r"dc-end
HN-start
start-kj
dc-start
dc-HN
LN-dc
HN-end
kj-sa
kj-HN
kj-dc";

        const INPUT_C: &str = r"fs-end
he-DX
fs-he
start-DX
pj-DX
end-zg
zg-sl
zg-pj
pj-he
RW-he
fs-DX
pj-RW
zg-RW
start-pj
he-WI
zg-he
pj-fs
start-RW";

        #[test]
        fn example_1_a() {
            assert_eq!(part_1(INPUT_A).unwrap(), 10);
        }

        #[test]
        fn example_1_b() {
            assert_eq!(part_1(INPUT_B).unwrap(), 19);
        }

        #[test]
        fn example_1_c() {
            assert_eq!(part_1(INPUT_C).unwrap(), 226);
        }

        #[test]
        fn example_2_a() {
            assert_eq!(part_2(INPUT_A).unwrap(), 36);
        }

        #[test]
        fn example_2_b() {
            assert_eq!(part_2(INPUT_B).unwrap(), 103);
        }

        #[test]
        fn example_2_c() {
            assert_eq!(part_2(INPUT_C).unwrap(), 3509);
        }
    }
}
