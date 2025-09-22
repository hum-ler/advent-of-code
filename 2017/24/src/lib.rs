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
        cmp::{Ordering, max},
        collections::HashSet,
        str::FromStr,
    };

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let components = input
            .lines()
            .map(str::parse)
            .collect::<Result<HashSet<_>>>()?;

        Ok(build_strongest_bridge(components))
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let components = input
            .lines()
            .map(str::parse)
            .collect::<Result<HashSet<_>>>()?;

        Ok(build_longest_bridge(components))
    }

    #[derive(Clone, Copy, Eq, Hash, PartialEq)]
    struct Component {
        port_1: u8,
        port_2: u8,
    }

    impl FromStr for Component {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((port_1, port_2)) = s.split_once('/') else {
                return Err(anyhow!("Cannot split input into ports: {}", s));
            };

            let port_1 = port_1.parse()?;
            let port_2 = port_2.parse()?;

            Ok(Self { port_1, port_2 })
        }
    }

    impl Component {
        fn has_port(&self, port: u8) -> bool {
            self.port_1 == port || self.port_2 == port
        }

        fn connect(&self, port: u8) -> u8 {
            if self.port_1 == port {
                self.port_2
            } else if self.port_2 == port {
                self.port_1
            } else {
                unreachable!()
            }
        }

        fn strength(&self) -> u32 {
            (self.port_1 + self.port_2) as u32
        }
    }

    #[derive(Default)]
    struct BridgeBuilder {
        port: u8,
        used: HashSet<Component>,
        avail: HashSet<Component>,
    }

    fn build_strongest_bridge(components: HashSet<Component>) -> u32 {
        let mut max_strength = u32::MIN;

        // Do exhaustive DFS.
        let mut process = vec![BridgeBuilder {
            avail: components.clone(),
            ..Default::default()
        }];
        while let Some(bridge_builder) = process.pop() {
            let extended_bridges = extend_bridge(&bridge_builder);

            if extended_bridges.is_empty() {
                max_strength = max(
                    max_strength,
                    bridge_builder.used.iter().map(Component::strength).sum(),
                );
            } else {
                process.extend(extended_bridges);
            }
        }

        max_strength
    }

    /// Extends the bridge by moving one [Component] (that fits [BridgeBuilder::port]) from
    /// [BridgeBuilder::avail] to [BridgeBuilder::used].
    ///
    /// Returns all possible [BridgeBuilder]s derived from moving one component.
    fn extend_bridge(bridge_builder: &BridgeBuilder) -> Vec<BridgeBuilder> {
        bridge_builder
            .avail
            .iter()
            .filter(|&component| component.has_port(bridge_builder.port))
            .map(|component| {
                let port = component.connect(bridge_builder.port);
                let mut used = bridge_builder.used.clone();
                used.insert(*component);
                let mut avail = bridge_builder.avail.clone();
                avail.remove(component);

                BridgeBuilder { port, used, avail }
            })
            .collect()
    }

    fn build_longest_bridge(components: HashSet<Component>) -> u32 {
        let mut max_length = usize::MIN;
        let mut max_strength = u32::MIN;

        // Do exhaustive DFS.
        let mut process = vec![BridgeBuilder {
            avail: components.clone(),
            ..Default::default()
        }];
        while let Some(bridge_builder) = process.pop() {
            let extended_bridges = extend_bridge(&bridge_builder);

            if extended_bridges.is_empty() {
                match max_length.cmp(&bridge_builder.used.len()) {
                    Ordering::Less => {
                        max_length = bridge_builder.used.len();
                        max_strength = bridge_builder.used.iter().map(Component::strength).sum();
                    }
                    Ordering::Equal => {
                        max_strength = max(
                            max_strength,
                            bridge_builder.used.iter().map(Component::strength).sum(),
                        );
                    }
                    Ordering::Greater => {}
                }
            } else {
                process.extend(extended_bridges);
            }
        }

        max_strength
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"0/2
2/2
2/3
3/4
3/5
0/1
10/1
9/10";

            assert_eq!(part_1(input).unwrap(), 31);
        }

        #[test]
        fn example_2() {
            let input = r"0/2
2/2
2/3
3/4
3/5
0/1
10/1
9/10";

            assert_eq!(part_2(input).unwrap(), 19);
        }
    }
}
