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

    use anyhow::{Context, Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let (instructions, nodes) = parse_input_into_instructions_and_nodes(input)?;

        count_redirects("AAA", &instructions, &nodes)
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        // We can run the instructions and observe the pattern:
        //
        //   "XXA" → ... → node_x
        //               ↗       ↘
        //              ↑        ...
        //               ↖       ↙
        //                 "XXZ"
        //
        // It just so happens that running from "XXA" to "XXZ" is the same length as "XXZ" cycling
        // back to itself. So we run the sequence once to get the cycle length, and then combine the
        // lengths by calculating the LCM.

        let (instructions, nodes) = parse_input_into_instructions_and_nodes(input)?;

        let start_nodes = nodes
            .keys()
            .filter(|key| key.ends_with('A'))
            .copied()
            .collect::<Vec<_>>();

        let cycle_lens = start_nodes
            .into_iter()
            .map(|node| count_redirects(node, &instructions, &nodes))
            .collect::<Result<Vec<_>>>()?;

        cycle_lens
            .into_iter()
            .reduce(lcm)
            .context("Cannot calculate LCM")
    }

    enum Instruction {
        Left,
        Right,
    }

    impl TryFrom<char> for Instruction {
        type Error = anyhow::Error;

        fn try_from(value: char) -> std::result::Result<Self, Self::Error> {
            match value {
                'L' => Ok(Self::Left),
                'R' => Ok(Self::Right),
                _ => Err(anyhow!("Invalid instruction: {}", value)),
            }
        }
    }

    /// {node => (left, right)}
    type Nodes<'a> = HashMap<&'a str, (&'a str, &'a str)>;

    fn parse_input_into_instructions_and_nodes(
        input: &str,
    ) -> Result<(Vec<Instruction>, Nodes<'_>)> {
        let Some((instructions, nodes)) = input.split_once("\n\n") else {
            bail!("Cannot split input into instructions and nodes: {}", input);
        };

        let instructions = instructions
            .chars()
            .map(char::try_into)
            .collect::<Result<Vec<_>>>()?;

        let nodes = nodes
            .lines()
            .map(|line| {
                let Some((node, left_right)) =
                    line.strip_suffix(')').and_then(|s| s.split_once(" = ("))
                else {
                    bail!("Cannot split input into node, and left and right: {}", line);
                };

                let Some((left, right)) = left_right.split_once(", ") else {
                    bail!("Cannot split input into left and right: {}", left_right);
                };

                Ok((node, (left, right)))
            })
            .collect::<Result<HashMap<_, _>>>()?;

        Ok((instructions, nodes))
    }

    fn count_redirects<'a>(
        mut node: &'a str,
        instructions: &[Instruction],
        nodes: &'a Nodes,
    ) -> Result<usize> {
        for (redirects, instruction) in instructions.iter().cycle().enumerate() {
            if node.ends_with('Z') {
                return Ok(redirects);
            }

            let Some((left, right)) = nodes.get(&node) else {
                bail!("Cannot retrieve redirection for node: {}", node);
            };

            match instruction {
                Instruction::Left => node = *left,
                Instruction::Right => node = *right,
            }
        }

        unreachable!()
    }

    fn lcm(a: usize, b: usize) -> usize {
        a * b / gcd(a, b)
    }

    fn gcd(a: usize, b: usize) -> usize {
        if b == 0 {
            return a;
        }

        gcd(b, a % b)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1_a() {
            let input = "RL

AAA = (BBB, CCC)
BBB = (DDD, EEE)
CCC = (ZZZ, GGG)
DDD = (DDD, DDD)
EEE = (EEE, EEE)
GGG = (GGG, GGG)
ZZZ = (ZZZ, ZZZ)";

            assert_eq!(part_1(input).unwrap(), 2);
        }

        #[test]
        fn example_1_b() {
            let input = "LLR

AAA = (BBB, BBB)
BBB = (AAA, ZZZ)
ZZZ = (ZZZ, ZZZ)";

            assert_eq!(part_1(input).unwrap(), 6);
        }

        #[test]
        fn example_2() {
            let input = "LR

11A = (11B, XXX)
11B = (XXX, 11Z)
11Z = (11B, XXX)
22A = (22B, XXX)
22B = (22C, 22C)
22C = (22Z, 22Z)
22Z = (22B, 22B)
XXX = (XXX, XXX)";

            assert_eq!(part_2(input).unwrap(), 6);
        }
    }
}
